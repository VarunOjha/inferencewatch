use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Provider, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EndpointStatus {
    Unknown,
    Operational,
    Degraded,
    RateLimited,
    Down,
    OverBudget,
    Paused,
}

/// The synthetic request a probe sends. Short by default to keep probing cheap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ProbePrompt {
    Short,
    Medium,
    Long,
}

impl ProbePrompt {
    pub fn text(self) -> String {
        const SENTENCE: &str = "The quick brown fox jumps over the lazy dog near the quiet river bank. ";
        const TASK: &str = "Count upward from one, one number per line, until you are told to stop.";

        let padding = match self {
            Self::Short => 0,
            Self::Medium => 32,
            Self::Long => 256,
        };

        format!("{}{TASK}", SENTENCE.repeat(padding))
    }

    /// Rough prompt size for cost forecasts before a provider reports usage.
    pub fn approximate_tokens(self) -> u64 {
        match self {
            Self::Short => 24,
            Self::Medium => 520,
            Self::Long => 4_000,
        }
    }
}

#[model]
pub struct Endpoint {
    pub id: u64,
    pub user_id: u64,
    pub credential_id: Option<u64>,
    pub name: String,
    pub provider: Provider,
    pub base_url: String,
    pub model: String,
    #[default]
    pub status: EndpointStatus,
    pub input_price: Option<Decimal>,
    pub output_price: Option<Decimal>,
    #[default]
    pub probe_enabled: bool,
    #[default]
    pub probe_interval_seconds: i32,
    #[default]
    pub probe_prompt: ProbePrompt,
    #[default]
    pub probe_max_tokens: i32,
    #[default]
    pub probe_timeout_seconds: i32,
    #[default]
    pub daily_budget: Decimal,
    #[default]
    pub consecutive_failures: i32,
    pub last_probed_at: Option<Timestamp>,
    pub next_probe_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Endpoint {
    /// Another user's endpoint is a 404, so its existence is not revealed.
    pub async fn owned(user: &User, id: u64) -> laravel::Result<Endpoint> {
        Endpoint::query()
            .filter(Endpoint::id.eq(id) & Endpoint::user_id.eq(user.id))
            .first_or_fail()
            .await
    }
}
