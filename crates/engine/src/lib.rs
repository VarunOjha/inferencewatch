//! InferenceWatch measurement engine.
//!
//! Streams one OpenAI-compatible chat completion, timestamps it on the client
//! side and derives the metrics defined in `docs/metrics.md`. On top of that
//! single measured request it offers cost estimation and a closed-loop load
//! generator for benchmarks.
//!
//! This crate must stay free of any web framework dependency so it can be
//! used as a library or through the `iw` CLI.
//!
//! ```no_run
//! use inferencewatch_engine::{ApiKey, ChatRequest, Endpoint, OpenAiCompatible, Provider};
//!
//! # async fn demo() -> Result<(), Box<dyn std::error::Error>> {
//! let endpoint = Endpoint::openrouter().with_api_key(ApiKey::from_env("OPENROUTER_API_KEY")?);
//! let client = OpenAiCompatible::new(endpoint)?;
//! let request = ChatRequest::prompt("openai/gpt-4o-mini", "Say hi.").with_max_tokens(16);
//! let result = client.chat(&request).await;
//! println!("{}", serde_json::to_string_pretty(&result)?);
//! # Ok(())
//! # }
//! ```

use serde::{Deserialize, Serialize};

mod client;
pub mod cost;
mod endpoint;
pub mod load;
#[cfg(feature = "mock")]
pub mod mock;
mod result;
mod secret;
mod sse;
pub mod stats;

pub use client::{ClientError, OpenAiCompatible, Provider};
pub use cost::{CostEstimate, Forecast, Pricing, forecast};
pub use endpoint::{
    ChatRequest, DEFAULT_TIMEOUT, Endpoint, Message, OLLAMA_BASE_URL, OPENROUTER_BASE_URL,
    VLLM_BASE_URL,
};
pub use load::{
    LoadEvent, LoadPlan, LoadReport, PlanError, RequestRecord, Stage, StageSummary, StopReason,
    run_load,
};
pub use result::{
    FailureClass, InterTokenStats, Metrics, Observation, Outcome, RequestResult, Timings, Usage,
};
pub use secret::{ApiKey, ApiKeyError};
pub use stats::Percentiles;
/// Cancellation token used to abort a load run (re-exported from `tokio-util`).
pub use tokio_util::sync::CancellationToken;

/// Where a value came from. Every stored and displayed metric carries one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provenance {
    /// Timed or counted by this engine on the client side of the connection.
    Measured,
    /// Taken from the provider's response, such as token usage or prices.
    ProviderReported,
    /// Computed from other values, or forecast before a run.
    Estimated,
}

impl Provenance {
    /// One-letter tag shown next to a metric in the UI and exports.
    pub const fn tag(self) -> char {
        match self {
            Self::Measured => 'M',
            Self::ProviderReported => 'R',
            Self::Estimated => 'E',
        }
    }
}

/// A value together with its [`Provenance`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Metric<T> {
    /// The value. Durations are milliseconds, money is US dollars.
    pub value: T,
    /// Where the value came from.
    pub provenance: Provenance,
}

impl<T> Metric<T> {
    /// A value timed or counted by the engine.
    pub const fn measured(value: T) -> Self {
        Self {
            value,
            provenance: Provenance::Measured,
        }
    }

    /// A value taken from the provider's response.
    pub const fn reported(value: T) -> Self {
        Self {
            value,
            provenance: Provenance::ProviderReported,
        }
    }

    /// A value computed from other values or forecast.
    pub const fn estimated(value: T) -> Self {
        Self {
            value,
            provenance: Provenance::Estimated,
        }
    }
}

/// Engine version, shared with the CLI.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provenance_tags_are_distinct() {
        let tags = [
            Provenance::Measured.tag(),
            Provenance::ProviderReported.tag(),
            Provenance::Estimated.tag(),
        ];
        assert_eq!(tags, ['M', 'R', 'E']);
    }

    #[test]
    fn provenance_serializes_as_snake_case() {
        let json = serde_json::to_string(&Metric::reported(3_u64)).unwrap();
        assert_eq!(json, r#"{"value":3,"provenance":"provider_reported"}"#);
    }
}
