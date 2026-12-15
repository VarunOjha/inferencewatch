//! Closed-loop load generator for benchmarks.
//!
//! A run is a list of [`Stage`]s. In each stage `concurrency` virtual users
//! send requests back to back (a new request starts as soon as one finishes)
//! until the stage's request count is reached. The run stops early when the
//! [`CancellationToken`] fires, the spend cap is reached or the maximum
//! duration elapses.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::task::JoinSet;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

use crate::cost::{CostEstimate, Forecast, Pricing, estimate_prompt_tokens, forecast};
use crate::result::{FailureClass, Observation, Outcome, RequestResult, Timings};
use crate::stats::Percentiles;
use crate::{ChatRequest, Metric, Provenance, Provider};

/// Tolerance for floating-point sums when comparing against the spend cap.
const EPSILON_USD: f64 = 1e-12;

/// One step of a benchmark: `requests` requests at a fixed `concurrency`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stage {
    /// Number of virtual users (requests in flight at once).
    pub concurrency: u32,
    /// Total requests to send in this stage.
    pub requests: u64,
}

/// A planned benchmark run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoadPlan {
    /// The request every virtual user sends.
    pub request: ChatRequest,
    /// Stages, run in order.
    pub stages: Vec<Stage>,
    /// Prices used to estimate cost. Required for a spend cap.
    pub pricing: Option<Pricing>,
    /// Hard spend cap in US dollars for the whole run.
    pub max_cost_usd: Option<f64>,
    /// Maximum wall-clock duration of the whole run, in milliseconds.
    pub max_duration_ms: Option<u64>,
}

/// Why a [`LoadPlan`] cannot run.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlanError {
    /// The plan has no stages.
    #[error("the plan has no stages")]
    NoStages,
    /// A stage has zero concurrency or zero requests.
    #[error("stage {0} needs a concurrency and a request count of at least 1")]
    EmptyStage(usize),
    /// A spend cap was set without prices to estimate cost from.
    #[error("a spend cap needs pricing")]
    CapWithoutPricing,
    /// The spend cap or a price is negative or not a number.
    #[error("the spend cap and prices must be finite and not negative")]
    InvalidAmount,
}

impl LoadPlan {
    /// A plan without pricing or caps.
    pub fn new(request: ChatRequest, stages: Vec<Stage>) -> Self {
        Self {
            request,
            stages,
            pricing: None,
            max_cost_usd: None,
            max_duration_ms: None,
        }
    }

    /// Sets the prices used for cost estimates.
    #[must_use]
    pub fn with_pricing(mut self, pricing: Pricing) -> Self {
        self.pricing = Some(pricing);
        self
    }

    /// Sets the hard spend cap in US dollars.
    #[must_use]
    pub fn with_max_cost_usd(mut self, usd: f64) -> Self {
        self.max_cost_usd = Some(usd);
        self
    }

    /// Sets the maximum duration of the run.
    #[must_use]
    pub fn with_max_duration(mut self, duration: Duration) -> Self {
        self.max_duration_ms = Some(duration.as_millis() as u64);
        self
    }

    /// Requests across all stages.
    pub fn total_requests(&self) -> u64 {
        self.stages.iter().map(|s| s.requests).sum()
    }

    /// Checks that the plan can run.
    pub fn validate(&self) -> Result<(), PlanError> {
        if self.stages.is_empty() {
            return Err(PlanError::NoStages);
        }
        if let Some(i) = self
            .stages
            .iter()
            .position(|s| s.concurrency == 0 || s.requests == 0)
        {
            return Err(PlanError::EmptyStage(i));
        }
        if self.max_cost_usd.is_some() && self.pricing.is_none() {
            return Err(PlanError::CapWithoutPricing);
        }
        let amounts = [
            self.max_cost_usd,
            self.pricing.map(|p| p.input_per_mtok_usd),
            self.pricing.map(|p| p.output_per_mtok_usd),
        ];
        if amounts.iter().flatten().any(|a| !a.is_finite() || *a < 0.0) {
            return Err(PlanError::InvalidAmount);
        }
        Ok(())
    }

    /// Cost forecast for the whole plan, `None` without pricing.
    ///
    /// Pass the tokens you expect per request; `max_tokens` is the safe upper
    /// bound for the completion side.
    pub fn forecast(
        &self,
        expected_prompt_tokens: u64,
        expected_completion_tokens: u64,
    ) -> Option<Forecast> {
        self.pricing.as_ref().map(|pricing| {
            forecast(
                pricing,
                self.total_requests(),
                expected_prompt_tokens,
                expected_completion_tokens,
            )
        })
    }

    /// Upper bound for the cost of one request, used to reserve budget before
    /// it is sent: estimated prompt tokens plus `max_tokens` output tokens.
    /// Without `max_tokens` the output side is unknown and not reserved.
    fn worst_case_request_usd(&self) -> f64 {
        self.pricing.map_or(0.0, |pricing| {
            pricing.cost_usd(
                estimate_prompt_tokens(self.request.prompt_chars()),
                u64::from(self.request.max_tokens.unwrap_or(0)),
            )
        })
    }
}

/// Why a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    /// Every stage sent all of its requests.
    Completed,
    /// The cancellation token fired.
    Aborted,
    /// The spend cap was reached, or the next request could have exceeded it.
    SpendCap,
    /// The maximum duration elapsed.
    MaxDuration,
}

/// One finished request inside a run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RequestRecord {
    /// Zero-based stage index.
    pub stage: usize,
    /// Zero-based launch order within the stage.
    pub seq: u64,
    /// The measured result.
    pub result: RequestResult,
    /// Estimated cost, when the plan has pricing.
    pub cost: Option<CostEstimate>,
}

/// Summary of one stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StageSummary {
    /// Zero-based stage index.
    pub stage: usize,
    /// Virtual users in this stage.
    pub concurrency: u32,
    /// Requests the stage was meant to send.
    pub requests_planned: u64,
    /// Requests that finished (successes plus errors). Requests still in
    /// flight when the run stopped are cancelled and not counted.
    pub count: u64,
    /// Requests that failed.
    pub errors: u64,
    /// Failures by class.
    pub errors_by_class: BTreeMap<FailureClass, u64>,
    /// TTFT percentiles over requests that produced a token, milliseconds (measured).
    pub ttft_ms: Option<Percentiles>,
    /// End-to-end latency percentiles over successful requests, milliseconds (measured).
    pub e2e_ms: Option<Percentiles>,
    /// Output tokens of successful requests. Provider-reported only when every
    /// success carried usage, otherwise estimated.
    pub output_tokens: Metric<u64>,
    /// Aggregate throughput: output tokens of successful requests divided by
    /// the stage's wall-clock duration. Provenance follows `output_tokens`
    /// (measured when provider-reported counts were used).
    pub tokens_per_second: Option<Metric<f64>>,
    /// Estimated cost of the stage in US dollars, when the plan has pricing.
    pub cost_usd: Option<Metric<f64>>,
    /// Wall-clock duration of the stage, milliseconds (measured).
    pub duration_ms: f64,
}

/// Progress of a run, delivered to the callback of [`run_load`] in order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum LoadEvent {
    /// A stage is about to send its first request.
    StageStarted {
        /// Zero-based stage index.
        stage: usize,
        /// Virtual users.
        concurrency: u32,
        /// Planned requests.
        requests: u64,
    },
    /// One request finished.
    Request(Box<RequestRecord>),
    /// A stage ended (completed or stopped early).
    StageFinished(StageSummary),
}

/// Final report of a run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoadReport {
    /// Why the run ended.
    pub stop_reason: StopReason,
    /// Summaries of the stages that started.
    pub stages: Vec<StageSummary>,
    /// Requests that finished across all stages.
    pub count: u64,
    /// Requests that failed across all stages.
    pub errors: u64,
    /// Accumulated estimated cost in US dollars, when the plan has pricing.
    pub cost_usd: Option<Metric<f64>>,
    /// Wall-clock duration of the run, milliseconds.
    pub duration_ms: f64,
}

/// Runs `plan` against `provider`.
///
/// `on_event` is called on the driving task for every [`LoadEvent`]; forward
/// into a channel from there if another task needs the progress.
///
/// Stopping rules:
/// - **Abort**: when `cancel` fires, requests in flight are cancelled and the
///   run ends with [`StopReason::Aborted`].
/// - **Spend cap**: before each request the worst-case cost of that request and
///   of all requests in flight (estimated prompt tokens plus `max_tokens`) is
///   reserved; a request is only sent while `spent + reserved <= cap`. When the
///   accumulated estimate reaches the cap the run stops and requests in flight
///   are cancelled. Set `max_tokens`, otherwise the output side cannot be reserved.
/// - **Max duration**: checked continuously; requests in flight are cancelled.
///
/// Requests cancelled in flight are not counted and their cost is unknown.
pub async fn run_load<P: Provider>(
    provider: Arc<P>,
    plan: &LoadPlan,
    cancel: CancellationToken,
    mut on_event: impl FnMut(LoadEvent),
) -> Result<LoadReport, PlanError> {
    plan.validate()?;
    let started = Instant::now();
    let deadline = plan
        .max_duration_ms
        .map(|ms| started + Duration::from_millis(ms));
    let worst_case = plan.worst_case_request_usd();
    let request = Arc::new(plan.request.clone());

    let mut spent = 0.0_f64;
    let mut stop = None;
    let mut stages = Vec::new();

    for (index, stage) in plan.stages.iter().enumerate() {
        on_event(LoadEvent::StageStarted {
            stage: index,
            concurrency: stage.concurrency,
            requests: stage.requests,
        });
        let stage_started = Instant::now();
        let mut acc = StageAccumulator::default();
        let mut in_flight: JoinSet<(u64, RequestResult)> = JoinSet::new();
        let mut launched = 0_u64;

        loop {
            if cancel.is_cancelled() {
                stop = Some(StopReason::Aborted);
            } else if deadline.is_some_and(|d| Instant::now() >= d) {
                stop = Some(StopReason::MaxDuration);
            }
            // Top up to `concurrency` requests in flight, budget permitting.
            while stop.is_none()
                && launched < stage.requests
                && in_flight.len() < stage.concurrency as usize
            {
                if let Some(cap) = plan.max_cost_usd {
                    let reserved = (in_flight.len() + 1) as f64 * worst_case;
                    if spent >= cap
                        || (in_flight.is_empty() && spent + reserved > cap + EPSILON_USD)
                    {
                        stop = Some(StopReason::SpendCap);
                        break;
                    }
                    if spent + reserved > cap + EPSILON_USD {
                        // Wait for a request in flight to release its reservation.
                        break;
                    }
                }
                let (provider, request, seq) = (provider.clone(), request.clone(), launched);
                in_flight.spawn(async move { (seq, provider.chat(&request).await) });
                launched += 1;
            }
            if stop.is_some() || in_flight.is_empty() {
                break;
            }

            tokio::select! {
                biased;
                () = cancel.cancelled() => stop = Some(StopReason::Aborted),
                () = sleep_until(deadline) => stop = Some(StopReason::MaxDuration),
                Some(joined) = in_flight.join_next() => {
                    let (seq, result) = match joined {
                        Ok(done) => done,
                        Err(e) => (u64::MAX, task_failure(&plan.request, &e)),
                    };
                    let cost = plan.pricing.map(|pricing| pricing.estimate(&result));
                    spent += cost.map_or(0.0, |c| c.usd);
                    acc.add(&result, cost);
                    on_event(LoadEvent::Request(Box::new(RequestRecord {
                        stage: index,
                        seq,
                        result,
                        cost,
                    })));
                }
            }
        }
        in_flight.shutdown().await;

        let summary = acc.summary(
            index,
            stage,
            stage_started.elapsed(),
            plan.pricing.is_some(),
        );
        on_event(LoadEvent::StageFinished(summary.clone()));
        stages.push(summary);
        if stop.is_some() {
            break;
        }
    }

    Ok(LoadReport {
        stop_reason: stop.unwrap_or(StopReason::Completed),
        count: stages.iter().map(|s| s.count).sum(),
        errors: stages.iter().map(|s| s.errors).sum(),
        cost_usd: plan.pricing.map(|_| Metric::estimated(spent)),
        duration_ms: ms(started.elapsed()),
        stages,
    })
}

async fn sleep_until(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => tokio::time::sleep_until(deadline).await,
        None => std::future::pending().await,
    }
}

fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

/// A provider task that panicked is reported as a stream failure, not propagated.
fn task_failure(request: &ChatRequest, error: &tokio::task::JoinError) -> RequestResult {
    RequestResult::from_observation(Observation {
        outcome: Outcome::failure(
            FailureClass::Stream,
            format!("request task failed: {error}"),
        ),
        started_at_unix_ms: 0,
        model_requested: request.model.clone(),
        prompt_chars: request.prompt_chars(),
        http_status: None,
        model: None,
        upstream_provider: None,
        finish_reason: None,
        usage: None,
        timings: Timings::default(),
    })
}

#[derive(Default)]
struct StageAccumulator {
    count: u64,
    errors_by_class: BTreeMap<FailureClass, u64>,
    ttft_ms: Vec<f64>,
    e2e_ms: Vec<f64>,
    output_tokens: u64,
    any_estimated_tokens: bool,
    cost_usd: f64,
}

impl StageAccumulator {
    fn add(&mut self, result: &RequestResult, cost: Option<CostEstimate>) {
        self.count += 1;
        self.cost_usd += cost.map_or(0.0, |c| c.usd);
        if let Some(ttft) = result.metrics.ttft_ms {
            self.ttft_ms.push(ttft.value);
        }
        match result.outcome.failure_class() {
            Some(class) => *self.errors_by_class.entry(class).or_default() += 1,
            None => {
                if let Some(e2e) = result.metrics.e2e_ms {
                    self.e2e_ms.push(e2e.value);
                }
                if let Some(tokens) = result.metrics.output_tokens {
                    self.output_tokens += tokens.value;
                    self.any_estimated_tokens |= tokens.provenance != Provenance::ProviderReported;
                }
            }
        }
    }

    fn summary(self, index: usize, stage: &Stage, elapsed: Duration, priced: bool) -> StageSummary {
        let seconds = elapsed.as_secs_f64();
        let reported = !self.any_estimated_tokens;
        let tokens_per_second = (seconds > 0.0 && self.output_tokens > 0).then(|| {
            let rate = self.output_tokens as f64 / seconds;
            if reported {
                Metric::measured(rate)
            } else {
                Metric::estimated(rate)
            }
        });
        StageSummary {
            stage: index,
            concurrency: stage.concurrency,
            requests_planned: stage.requests,
            count: self.count,
            errors: self.errors_by_class.values().sum(),
            errors_by_class: self.errors_by_class,
            ttft_ms: Percentiles::of(self.ttft_ms),
            e2e_ms: Percentiles::of(self.e2e_ms),
            output_tokens: if reported {
                Metric::reported(self.output_tokens)
            } else {
                Metric::estimated(self.output_tokens)
            },
            tokens_per_second,
            cost_usd: priced.then(|| Metric::estimated(self.cost_usd)),
            duration_ms: ms(elapsed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(stages: Vec<Stage>) -> LoadPlan {
        LoadPlan::new(ChatRequest::prompt("m", "hello"), stages)
    }

    #[test]
    fn validation() {
        let stage = Stage {
            concurrency: 2,
            requests: 4,
        };
        assert_eq!(plan(vec![]).validate(), Err(PlanError::NoStages));
        let empty = Stage {
            concurrency: 0,
            requests: 4,
        };
        assert_eq!(
            plan(vec![stage, empty]).validate(),
            Err(PlanError::EmptyStage(1))
        );
        assert_eq!(
            plan(vec![stage]).with_max_cost_usd(1.0).validate(),
            Err(PlanError::CapWithoutPricing)
        );
        assert_eq!(
            plan(vec![stage])
                .with_pricing(Pricing::new(1.0, 1.0))
                .with_max_cost_usd(f64::NAN)
                .validate(),
            Err(PlanError::InvalidAmount)
        );
        assert_eq!(plan(vec![stage]).validate(), Ok(()));
    }

    #[test]
    fn plan_forecast_covers_all_stages() {
        let stages = [1, 4, 8].map(|concurrency| Stage {
            concurrency,
            requests: 20,
        });
        let plan = plan(stages.to_vec()).with_pricing(Pricing::new(1.0, 2.0));
        assert_eq!(plan.total_requests(), 60);
        let f = plan.forecast(100, 50).unwrap();
        // 60 × (100 × 1 + 50 × 2) / 1e6
        assert!((f.usd - 0.012).abs() < 1e-12);
    }
}
