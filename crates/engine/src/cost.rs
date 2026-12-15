//! Cost estimation. Every value produced here is [`Provenance::Estimated`].

use serde::{Deserialize, Serialize};

use crate::{Provenance, RequestResult};

/// Price of a model in US dollars per million tokens.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Pricing {
    /// Price of one million prompt (input) tokens.
    pub input_per_mtok_usd: f64,
    /// Price of one million completion (output) tokens.
    pub output_per_mtok_usd: f64,
}

/// Estimated cost of one request.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CostEstimate {
    /// Estimated cost in US dollars.
    pub usd: f64,
    /// Prompt tokens the estimate is based on.
    pub prompt_tokens: u64,
    /// Completion tokens the estimate is based on.
    pub completion_tokens: u64,
    /// Always [`Provenance::Estimated`].
    pub provenance: Provenance,
}

/// Forecast cost of a planned run.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Forecast {
    /// Planned number of requests.
    pub requests: u64,
    /// Expected prompt tokens across the run.
    pub prompt_tokens: u64,
    /// Expected completion tokens across the run.
    pub completion_tokens: u64,
    /// Forecast cost in US dollars.
    pub usd: f64,
    /// Always [`Provenance::Estimated`].
    pub provenance: Provenance,
}

/// Rough prompt token count for text of `chars` characters (4 characters per
/// token, rounded up). Used only when the provider reports no usage.
pub const fn estimate_prompt_tokens(chars: u64) -> u64 {
    chars.div_ceil(4)
}

impl Pricing {
    /// Prices in US dollars per million tokens.
    pub const fn new(input_per_mtok_usd: f64, output_per_mtok_usd: f64) -> Self {
        Self {
            input_per_mtok_usd,
            output_per_mtok_usd,
        }
    }

    /// Usage × price, in US dollars.
    pub fn cost_usd(&self, prompt_tokens: u64, completion_tokens: u64) -> f64 {
        (prompt_tokens as f64 * self.input_per_mtok_usd
            + completion_tokens as f64 * self.output_per_mtok_usd)
            / 1_000_000.0
    }

    /// Estimated cost of one measured request.
    ///
    /// - Requests that never got an HTTP 2xx cost nothing.
    /// - With provider usage: `usage × price`.
    /// - Without usage: prompt tokens from [`estimate_prompt_tokens`] and one
    ///   output token per content chunk received.
    pub fn estimate(&self, result: &RequestResult) -> CostEstimate {
        let billed = matches!(result.http_status, Some(200..=299));
        let (prompt_tokens, completion_tokens) = match result.usage {
            _ if !billed => (0, 0),
            Some(usage) => (usage.prompt_tokens, usage.completion_tokens),
            None => (
                estimate_prompt_tokens(result.prompt_chars),
                result.content_chunks(),
            ),
        };
        CostEstimate {
            usd: self.cost_usd(prompt_tokens, completion_tokens),
            prompt_tokens,
            completion_tokens,
            provenance: Provenance::Estimated,
        }
    }
}

/// Forecast for a planned run: `requests × expected tokens × price`.
pub fn forecast(
    pricing: &Pricing,
    requests: u64,
    expected_prompt_tokens: u64,
    expected_completion_tokens: u64,
) -> Forecast {
    let prompt_tokens = requests.saturating_mul(expected_prompt_tokens);
    let completion_tokens = requests.saturating_mul(expected_completion_tokens);
    Forecast {
        requests,
        prompt_tokens,
        completion_tokens,
        usd: pricing.cost_usd(prompt_tokens, completion_tokens),
        provenance: Provenance::Estimated,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FailureClass, Observation, Outcome, Timings, Usage};

    fn result(status: Option<u16>, usage: Option<Usage>, chunks: usize) -> RequestResult {
        RequestResult::from_observation(Observation {
            outcome: if status == Some(200) {
                Outcome::Success
            } else {
                Outcome::failure(FailureClass::Http5xx, "x")
            },
            started_at_unix_ms: 0,
            model_requested: "m".into(),
            prompt_chars: 41,
            http_status: status,
            model: None,
            upstream_provider: None,
            finish_reason: None,
            usage,
            timings: Timings {
                chunks_ms: vec![1.0; chunks],
                end_ms: 2.0,
                ..Timings::default()
            },
        })
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-12
    }

    #[test]
    fn usage_times_price() {
        let pricing = Pricing::new(3.0, 15.0);
        assert!(close(pricing.cost_usd(1_000_000, 1_000_000), 18.0));
        let usage = Usage {
            prompt_tokens: 1_000,
            completion_tokens: 200,
        };
        let est = pricing.estimate(&result(Some(200), Some(usage), 50));
        // 1000 × 3 / 1e6 + 200 × 15 / 1e6
        assert!(close(est.usd, 0.006), "{}", est.usd);
        assert_eq!((est.prompt_tokens, est.completion_tokens), (1_000, 200));
        assert_eq!(est.provenance, Provenance::Estimated);
    }

    #[test]
    fn without_usage_falls_back_to_chars_and_chunks() {
        let est = Pricing::new(1.0, 2.0).estimate(&result(Some(200), None, 10));
        // ceil(41 / 4) = 11 prompt tokens, 10 chunks
        assert_eq!((est.prompt_tokens, est.completion_tokens), (11, 10));
        assert!(close(est.usd, (11.0 + 20.0) / 1e6));
    }

    #[test]
    fn failed_http_requests_cost_nothing() {
        let pricing = Pricing::new(1.0, 2.0);
        assert_eq!(pricing.estimate(&result(Some(500), None, 0)).usd, 0.0);
        assert_eq!(pricing.estimate(&result(None, None, 0)).usd, 0.0);
    }

    #[test]
    fn forecast_multiplies_requests_tokens_and_price() {
        let f = forecast(&Pricing::new(0.5, 1.5), 60, 100, 200);
        assert_eq!(
            (f.requests, f.prompt_tokens, f.completion_tokens),
            (60, 6_000, 12_000)
        );
        // 6000 × 0.5 / 1e6 + 12000 × 1.5 / 1e6
        assert!(close(f.usd, 0.021), "{}", f.usd);
        assert_eq!(f.provenance, Provenance::Estimated);
    }
}
