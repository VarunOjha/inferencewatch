use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{ProbePrompt, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum BenchmarkStatus {
    Queued,
    Running,
    Completed,
    Aborted,
    SpendCap,
    MaxDuration,
    Failed,
}

impl BenchmarkStatus {
    pub fn is_active(self) -> bool {
        matches!(self, Self::Queued | Self::Running)
    }
}

/// One on-demand load test: a sweep over concurrency levels against one endpoint.
#[model]
pub struct Benchmark {
    pub id: u64,
    pub user_id: u64,
    pub endpoint_id: u64,
    #[default]
    pub status: BenchmarkStatus,
    pub concurrency: String,
    pub requests_per_stage: i32,
    #[default]
    pub prompt: ProbePrompt,
    pub max_tokens: i32,
    pub max_cost: f64,
    #[default]
    pub forecast_cost: f64,
    #[default]
    pub cost: f64,
    pub requests_total: i32,
    #[default]
    pub requests_done: i32,
    #[default]
    pub errors: i32,
    pub stages: serde_json::Value,
    #[default]
    pub abort_requested: bool,
    #[default]
    pub is_baseline: bool,
    pub error: Option<String>,
    pub started_at: Option<Timestamp>,
    pub finished_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Benchmark {
    pub const MAX_CONCURRENCY: u32 = 64;
    pub const MAX_STAGES: usize = 6;

    pub async fn owned(user: &User, id: u64) -> laravel::Result<Benchmark> {
        Benchmark::query()
            .filter(Benchmark::id.eq(id) & Benchmark::user_id.eq(user.id))
            .first_or_fail()
            .await
    }

    /// "1, 4,8" becomes [1, 4, 8]. `None` when any level is not a number within the limits.
    pub fn parse_concurrency(input: &str) -> Option<Vec<u32>> {
        let levels: Vec<u32> = input
            .split(',')
            .map(|level| {
                level
                    .trim()
                    .parse::<u32>()
                    .ok()
                    .filter(|level| (1..=Self::MAX_CONCURRENCY).contains(level))
            })
            .collect::<Option<_>>()?;

        (!levels.is_empty() && levels.len() <= Self::MAX_STAGES).then_some(levels)
    }

    pub fn levels(&self) -> Vec<u32> {
        Self::parse_concurrency(&self.concurrency).unwrap_or_default()
    }
}
