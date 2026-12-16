use laravel::model::model;
use laravel::time::Timestamp;

/// One measured request: a scheduled probe, a manual probe, or one benchmark request.
///
/// Timings are measured by the engine. `ttft_ms` is the first generated token of any kind,
/// reasoning included; `ttfa_ms` is the first token of the answer itself. Token counts are provider-reported when
/// `tokens_reported` is true and estimated otherwise.
#[model]
pub struct Sample {
    pub id: u64,
    pub endpoint_id: u64,
    pub user_id: u64,
    pub benchmark_id: Option<i64>,
    pub stage: Option<i32>,
    pub outcome: String,
    pub http_status: Option<i32>,
    pub ttft_ms: Option<f64>,
    pub ttfa_ms: Option<f64>,
    pub e2e_ms: Option<f64>,
    pub tpot_ms: Option<f64>,
    pub tokens_per_second: Option<f64>,
    pub itl_p50_ms: Option<f64>,
    pub itl_p95_ms: Option<f64>,
    pub itl_max_ms: Option<f64>,
    pub prompt_tokens: Option<i32>,
    pub completion_tokens: Option<i32>,
    #[default]
    pub tokens_reported: bool,
    pub upstream: Option<String>,
    pub error: Option<String>,
    pub measured_at: Timestamp,
}

impl Sample {
    pub const OK: &'static str = "ok";
    pub const RATE_LIMITED: &'static str = "rate_limited";

    pub fn succeeded(&self) -> bool {
        self.outcome == Self::OK
    }
}
