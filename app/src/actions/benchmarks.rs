use std::sync::Arc;
use std::time::Duration;

use inferencewatch_engine::{
    CancellationToken, ChatRequest, LoadEvent, LoadPlan, LoadReport, Stage, StageSummary, StopReason, run_load,
};
use laravel::model::update;
use tokio::sync::mpsc;

use crate::actions::probes;
use crate::models::{Benchmark, BenchmarkStatus, Endpoint};

/// No benchmark runs longer than this, whatever its plan.
const MAX_DURATION: Duration = Duration::from_secs(20 * 60);
const ABORT_POLL: Duration = Duration::from_millis(750);

/// The engine plan for a benchmark: one stage per concurrency level, capped by cost and time.
pub fn plan(benchmark: &Benchmark, endpoint: &Endpoint) -> LoadPlan {
    let request = ChatRequest::prompt(endpoint.model.clone(), benchmark.prompt.text())
        .with_max_tokens(benchmark.max_tokens.max(1) as u32)
        .with_temperature(0.0)
        .with_timeout(Duration::from_secs(endpoint.probe_timeout_seconds.max(1) as u64 * 2));
    let stages = benchmark
        .levels()
        .into_iter()
        .map(|concurrency| Stage {
            concurrency,
            requests: benchmark.requests_per_stage.max(1) as u64,
        })
        .collect();

    let plan = LoadPlan::new(request, stages).with_max_duration(MAX_DURATION);

    // An unpriced endpoint (local or free) cannot spend, and the engine refuses a cap without prices...
    match probes::pricing(endpoint) {
        Some(pricing) => plan.with_pricing(pricing).with_max_cost_usd(benchmark.max_cost),
        None => plan,
    }
}

/// Estimated cost of the whole run, before anything is sent. Zero for unpriced endpoints.
pub fn forecast(benchmark: &Benchmark, endpoint: &Endpoint) -> f64 {
    plan(benchmark, endpoint)
        .forecast(
            benchmark.prompt.approximate_tokens(),
            benchmark.max_tokens.max(1) as u64,
        )
        .map_or(0.0, |forecast| forecast.usd)
}

/// Run the benchmark to its end, storing every request as a sample and progress as it happens.
pub async fn run(benchmark: &mut Benchmark) -> laravel::Result<()> {
    let endpoint = Endpoint::find_or_fail(benchmark.endpoint_id).await?;
    let client = Arc::new(probes::client(&endpoint).await?);
    let plan = plan(benchmark, &endpoint);
    let cancel = CancellationToken::new();
    let (events, received) = mpsc::unbounded_channel();

    update!(benchmark {
        status: BenchmarkStatus::Running,
        started_at: laravel::now()
    })
    .await?;

    // The engine reports through a plain callback, so events cross a channel to reach async storage...
    let load = run_load(client, &plan, cancel.clone(), move |event| {
        let _ = events.send(event);
    });
    let (report, stored) = tokio::join!(load, store(benchmark, &endpoint, received, cancel));

    stored?;

    match report {
        Ok(report) => finish(benchmark, &report).await,
        Err(error) => {
            update!(benchmark {
                status: BenchmarkStatus::Failed,
                error: error.to_string(),
                finished_at: laravel::now(),
            })
            .await?;

            Ok(())
        }
    }
}

async fn store(
    benchmark: &mut Benchmark,
    endpoint: &Endpoint,
    mut events: mpsc::UnboundedReceiver<LoadEvent>,
    cancel: CancellationToken,
) -> laravel::Result<()> {
    let mut stages: Vec<StageSummary> = Vec::new();
    let mut poll = tokio::time::interval(ABORT_POLL);

    loop {
        tokio::select! {
            event = events.recv() => {
                let Some(event) = event else { return Ok(()) };

                match event {
                    LoadEvent::StageStarted { .. } => {}
                    LoadEvent::Request(record) => {
                        let sample = probes::record(endpoint, &record.result, Some(benchmark.id as i64), Some(record.stage as i32)).await?;
                        let errors = benchmark.errors + i32::from(!sample.succeeded());

                        update!(benchmark {
                            requests_done: benchmark.requests_done + 1,
                            errors,
                            cost: benchmark.cost + sample.cost,
                        })
                        .await?;
                    }
                    LoadEvent::StageFinished(summary) => {
                        stages.push(summary);
                        update!(benchmark { stages: serde_json::to_value(&stages).unwrap_or_default() }).await?;
                    }
                }
            }
            _ = poll.tick() => {
                if Benchmark::find(benchmark.id).await?.is_none_or(|current| current.abort_requested) {
                    cancel.cancel();
                }
            }
        }
    }
}

async fn finish(benchmark: &mut Benchmark, report: &LoadReport) -> laravel::Result<()> {
    let status = match report.stop_reason {
        StopReason::Completed => BenchmarkStatus::Completed,
        StopReason::Aborted => BenchmarkStatus::Aborted,
        StopReason::SpendCap => BenchmarkStatus::SpendCap,
        StopReason::MaxDuration => BenchmarkStatus::MaxDuration,
    };

    update!(benchmark {
        status,
        stages: serde_json::to_value(&report.stages).unwrap_or_default(),
        finished_at: laravel::now(),
    })
    .await?;

    Ok(())
}
