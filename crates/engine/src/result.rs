//! The result of one measured request. Everything here serializes to JSON.

use serde::{Deserialize, Serialize};

use crate::stats::{percentile, sort};
use crate::{Metric, Provenance};

/// Why a request failed. Matches the error classes in `docs/metrics.md`,
/// plus `connect` for failures before any HTTP exchange.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureClass {
    /// The total request timeout elapsed (before headers or mid-stream).
    Timeout,
    /// DNS, TCP or TLS connection failed.
    Connect,
    /// HTTP 4xx other than 429. Any other unexpected non-2xx status below 500
    /// (for example an unfollowed redirect) is also reported here.
    Http4xx,
    /// HTTP 429.
    RateLimited,
    /// HTTP 5xx.
    Http5xx,
    /// The stream broke: dropped connection, error event, or end without `[DONE]`.
    Stream,
}

impl FailureClass {
    /// Stable lower-case name, identical to the serialized form.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Timeout => "timeout",
            Self::Connect => "connect",
            Self::Http4xx => "http_4xx",
            Self::RateLimited => "rate_limited",
            Self::Http5xx => "http_5xx",
            Self::Stream => "stream",
        }
    }
}

/// How a request ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Outcome {
    /// HTTP 2xx and the stream ended cleanly.
    Success,
    /// The request failed. Timings captured before the failure are kept in the result.
    Failure {
        /// Failure class.
        class: FailureClass,
        /// Human-readable detail. Never contains the API key.
        message: String,
        /// `Retry-After` in seconds, when a 429 carried one in delta-seconds form.
        retry_after_secs: Option<u64>,
    },
}

impl Outcome {
    /// A failure without a `Retry-After`.
    pub fn failure(class: FailureClass, message: impl Into<String>) -> Self {
        Self::Failure {
            class,
            message: message.into(),
            retry_after_secs: None,
        }
    }

    /// `true` for [`Outcome::Success`].
    pub const fn is_success(&self) -> bool {
        matches!(self, Self::Success)
    }

    /// The failure class, or `None` on success.
    pub const fn failure_class(&self) -> Option<FailureClass> {
        match self {
            Self::Success => None,
            Self::Failure { class, .. } => Some(*class),
        }
    }
}

/// Token usage as reported by the provider (provenance: provider-reported).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    /// `usage.prompt_tokens`.
    pub prompt_tokens: u64,
    /// `usage.completion_tokens`.
    pub completion_tokens: u64,
}

/// Raw timestamps of one request, in milliseconds after `t_send` (provenance: measured).
///
/// `t_send` is taken immediately before the request is handed to the HTTP
/// client, so the first request on a new connection includes DNS, TCP and TLS
/// setup.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Timings {
    /// `t_headers`: response status and headers received.
    pub headers_ms: Option<f64>,
    /// `t_first`: first chunk carrying a generated token of any kind, reasoning
    /// ("thinking") or answer text.
    pub first_token_ms: Option<f64>,
    /// `t_answer`: first chunk with non-empty answer text. Equal to
    /// `first_token_ms` for a model that does not reason first; `None` when the
    /// response ended before any answer text (for example, the token limit was
    /// used up by reasoning).
    #[serde(default)]
    pub first_answer_ms: Option<f64>,
    /// Arrival time of every chunk carrying generated tokens, reasoning and answer alike.
    pub chunks_ms: Vec<f64>,
    /// How many of those chunks carried reasoning instead of answer text.
    #[serde(default)]
    pub reasoning_chunks: u64,
    /// `t_end`: stream closed, or the moment the failure was detected.
    pub end_ms: f64,
}

/// Distribution of gaps between consecutive token chunks, reasoning included (provenance: measured).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InterTokenStats {
    /// Every gap `t_i − t_(i−1)` in arrival order, milliseconds.
    pub gaps_ms: Vec<f64>,
    /// Median gap.
    pub p50_ms: f64,
    /// 95th percentile gap.
    pub p95_ms: f64,
    /// Largest gap.
    pub max_ms: f64,
    /// Always [`Provenance::Measured`].
    pub provenance: Provenance,
}

/// Metrics derived from one request, each with its provenance.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Metrics {
    /// Time to first token, `t_first − t_send`: the first generated token of any
    /// kind, reasoning included. Present whenever a token chunk arrived.
    pub ttft_ms: Option<Metric<f64>>,
    /// Time to first answer token, `t_answer − t_send`. Larger than `ttft_ms` by
    /// the time the model spent reasoning; absent when no answer text arrived.
    #[serde(default)]
    pub ttfa_ms: Option<Metric<f64>>,
    /// End-to-end latency, `t_end − t_send`. Success only.
    pub e2e_ms: Option<Metric<f64>>,
    /// Time per output token, `(t_end − t_first) / (output_tokens − 1)`. Success
    /// only, needs at least two output tokens.
    pub tpot_ms: Option<Metric<f64>>,
    /// `output_tokens / (t_end − t_first)`. Success only.
    pub tokens_per_second: Option<Metric<f64>>,
    /// Inter-token latency. Present when at least two token chunks arrived.
    pub inter_token: Option<InterTokenStats>,
    /// Output tokens, reasoning included: provider usage when present, otherwise the token chunk count (estimated).
    pub output_tokens: Option<Metric<u64>>,
    /// Prompt tokens from provider usage.
    pub prompt_tokens: Option<Metric<u64>>,
}

/// Everything observed about one request, before metrics are derived.
///
/// The built-in client fills this in; custom [`crate::Provider`]
/// implementations can build one and call [`RequestResult::from_observation`].
#[derive(Debug, Clone, PartialEq)]
pub struct Observation {
    /// How the request ended.
    pub outcome: Outcome,
    /// Wall-clock send time, milliseconds since the Unix epoch.
    pub started_at_unix_ms: u64,
    /// Model named in the request.
    pub model_requested: String,
    /// Characters in the prompt messages.
    pub prompt_chars: u64,
    /// HTTP status, when response headers arrived.
    pub http_status: Option<u16>,
    /// `model` from the response.
    pub model: Option<String>,
    /// Upstream provider, when the response reveals it.
    pub upstream_provider: Option<String>,
    /// Last `finish_reason` seen.
    pub finish_reason: Option<String>,
    /// Provider-reported usage.
    pub usage: Option<Usage>,
    /// Raw timestamps.
    pub timings: Timings,
}

/// One measured request: outcome, raw timings and derived metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RequestResult {
    /// Success or a classified failure.
    pub outcome: Outcome,
    /// Wall-clock send time, milliseconds since the Unix epoch.
    pub started_at_unix_ms: u64,
    /// Model named in the request.
    pub model_requested: String,
    /// Characters in the prompt messages (measured; basis for estimating
    /// prompt tokens when usage is absent).
    pub prompt_chars: u64,
    /// HTTP status, when response headers arrived.
    pub http_status: Option<u16>,
    /// `model` from the response (provider-reported).
    pub model: Option<String>,
    /// Upstream provider, when the response reveals it (OpenRouter's `provider` field).
    pub upstream_provider: Option<String>,
    /// Last `finish_reason` seen (provider-reported).
    pub finish_reason: Option<String>,
    /// Provider-reported token usage.
    pub usage: Option<Usage>,
    /// Raw timestamps (measured).
    pub timings: Timings,
    /// Derived metrics.
    pub metrics: Metrics,
}

impl RequestResult {
    /// Derives the metrics of `docs/metrics.md` from an observation.
    pub fn from_observation(obs: Observation) -> Self {
        let metrics = derive_metrics(&obs);
        Self {
            outcome: obs.outcome,
            started_at_unix_ms: obs.started_at_unix_ms,
            model_requested: obs.model_requested,
            prompt_chars: obs.prompt_chars,
            http_status: obs.http_status,
            model: obs.model,
            upstream_provider: obs.upstream_provider,
            finish_reason: obs.finish_reason,
            usage: obs.usage,
            timings: obs.timings,
            metrics,
        }
    }

    /// `true` when the request succeeded.
    pub const fn is_success(&self) -> bool {
        self.outcome.is_success()
    }

    /// Number of chunks that carried generated tokens, reasoning and answer alike.
    pub fn content_chunks(&self) -> u64 {
        self.timings.chunks_ms.len() as u64
    }
}

fn derive_metrics(obs: &Observation) -> Metrics {
    let t = &obs.timings;
    let success = obs.outcome.is_success();
    let chunks = t.chunks_ms.len() as u64;

    let output_tokens = match obs.usage {
        Some(usage) => Some(Metric::reported(usage.completion_tokens)),
        None if success || chunks > 0 => Some(Metric::estimated(chunks)),
        None => None,
    };
    // Rates divide a measured duration by the token count: measured when the
    // count is the provider's, estimated when it is the chunk count.
    let rate = |value: f64| match output_tokens.map(|m| m.provenance) {
        Some(Provenance::ProviderReported) => Metric::measured(value),
        _ => Metric::estimated(value),
    };

    let generation_ms = t.first_token_ms.filter(|_| success).map(|first| t.end_ms - first);
    let tokens = output_tokens.map_or(0, |m| m.value);
    let tpot_ms = generation_ms
        .filter(|_| tokens > 1)
        .map(|ms| rate(ms / (tokens - 1) as f64));
    let tokens_per_second = generation_ms
        .filter(|ms| *ms > 0.0 && tokens > 0)
        .map(|ms| rate(tokens as f64 / (ms / 1000.0)));

    let gaps_ms: Vec<f64> = t.chunks_ms.windows(2).map(|w| w[1] - w[0]).collect();
    let inter_token = (!gaps_ms.is_empty()).then(|| {
        let mut sorted = gaps_ms.clone();
        sort(&mut sorted);
        InterTokenStats {
            p50_ms: percentile(&sorted, 50.0).unwrap_or_default(),
            p95_ms: percentile(&sorted, 95.0).unwrap_or_default(),
            max_ms: sorted.last().copied().unwrap_or_default(),
            gaps_ms,
            provenance: Provenance::Measured,
        }
    });

    Metrics {
        ttft_ms: t.first_token_ms.map(Metric::measured),
        ttfa_ms: t.first_answer_ms.map(Metric::measured),
        e2e_ms: success.then(|| Metric::measured(t.end_ms)),
        tpot_ms,
        tokens_per_second,
        inter_token,
        output_tokens,
        prompt_tokens: obs.usage.map(|u| Metric::reported(u.prompt_tokens)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn observation(usage: Option<Usage>, outcome: Outcome) -> Observation {
        Observation {
            outcome,
            started_at_unix_ms: 1,
            model_requested: "m".into(),
            prompt_chars: 8,
            http_status: Some(200),
            model: Some("m".into()),
            upstream_provider: None,
            finish_reason: Some("stop".into()),
            usage,
            timings: Timings {
                headers_ms: Some(50.0),
                first_token_ms: Some(100.0),
                first_answer_ms: Some(100.0),
                chunks_ms: vec![100.0, 110.0, 130.0, 160.0, 200.0],
                reasoning_chunks: 0,
                end_ms: 300.0,
            },
        }
    }

    #[test]
    fn metrics_follow_the_definitions_with_usage() {
        let usage = Usage {
            prompt_tokens: 9,
            completion_tokens: 11,
        };
        let r = RequestResult::from_observation(observation(Some(usage), Outcome::Success));
        let m = &r.metrics;
        assert_eq!(m.ttft_ms, Some(Metric::measured(100.0)));
        assert_eq!(m.e2e_ms, Some(Metric::measured(300.0)));
        // (300 - 100) / (11 - 1)
        assert_eq!(m.tpot_ms, Some(Metric::measured(20.0)));
        // 11 / 0.2 s
        assert_eq!(m.tokens_per_second, Some(Metric::measured(55.0)));
        assert_eq!(m.output_tokens, Some(Metric::reported(11)));
        assert_eq!(m.prompt_tokens, Some(Metric::reported(9)));
        let it = m.inter_token.as_ref().unwrap();
        assert_eq!(it.gaps_ms, vec![10.0, 20.0, 30.0, 40.0]);
        assert_eq!((it.p50_ms, it.p95_ms, it.max_ms), (20.0, 40.0, 40.0));
        assert_eq!(it.provenance, Provenance::Measured);
    }

    #[test]
    fn without_usage_tokens_are_chunks_and_estimated() {
        let r = RequestResult::from_observation(observation(None, Outcome::Success));
        let m = &r.metrics;
        assert_eq!(m.output_tokens, Some(Metric::estimated(5)));
        assert_eq!(m.prompt_tokens, None);
        // (300 - 100) / (5 - 1)
        assert_eq!(m.tpot_ms, Some(Metric::estimated(50.0)));
        assert_eq!(m.tokens_per_second, Some(Metric::estimated(25.0)));
        assert_eq!(m.ttft_ms.unwrap().provenance, Provenance::Measured);
    }

    #[test]
    fn failure_keeps_ttft_and_gaps_but_no_completion_metrics() {
        let outcome = Outcome::failure(FailureClass::Stream, "dropped");
        let r = RequestResult::from_observation(observation(None, outcome));
        let m = &r.metrics;
        assert_eq!(m.ttft_ms, Some(Metric::measured(100.0)));
        assert!(m.e2e_ms.is_none() && m.tpot_ms.is_none() && m.tokens_per_second.is_none());
        assert_eq!(m.inter_token.as_ref().unwrap().gaps_ms.len(), 4);
        assert_eq!(r.timings.end_ms, 300.0);
    }

    #[test]
    fn single_token_has_no_tpot() {
        let mut obs = observation(None, Outcome::Success);
        obs.timings.chunks_ms.truncate(1);
        let m = RequestResult::from_observation(obs).metrics;
        assert!(m.tpot_ms.is_none() && m.inter_token.is_none());
        assert_eq!(m.tokens_per_second, Some(Metric::estimated(5.0)));
    }

    #[test]
    fn result_round_trips_through_json() {
        let outcome = Outcome::Failure {
            class: FailureClass::RateLimited,
            message: "HTTP 429".into(),
            retry_after_secs: Some(7),
        };
        let r = RequestResult::from_observation(observation(None, outcome));
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains(r#""status":"failure""#) && json.contains(r#""class":"rate_limited""#));
        assert_eq!(serde_json::from_str::<RequestResult>(&json).unwrap(), r);
    }
}
