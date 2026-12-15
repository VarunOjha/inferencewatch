//! Read-side queries over samples for dashboards. PostgreSQL only (percentile_cont, FILTER).

use laravel::db;
use laravel::time::{Timestamp, ToSpan};
use serde::Serialize;

/// Aggregates for one endpoint over a window. Timings are measured; cost is estimated.
#[derive(Clone, Debug, Default, Serialize, db::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub endpoint_id: i64,
    pub total: i64,
    pub ok: i64,
    pub rate_limited: i64,
    pub ttft_p50: Option<f64>,
    pub ttft_p95: Option<f64>,
    pub ttft_p99: Option<f64>,
    pub e2e_p50: Option<f64>,
    pub e2e_p95: Option<f64>,
    pub e2e_p99: Option<f64>,
    pub tpot: Option<f64>,
    pub itl_p95: Option<f64>,
    pub tokens_per_second: Option<f64>,
    pub cost: f64,
}

/// One time bucket of a latency series.
#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct Point {
    pub at: Timestamp,
    pub p50: Option<f64>,
    pub p95: Option<f64>,
    pub p99: Option<f64>,
    pub total: i64,
    pub ok: i64,
    pub cost: f64,
}

/// One probe in an endpoint's recent history, oldest first within an endpoint.
#[derive(Clone, Debug, Serialize, db::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Beat {
    pub endpoint_id: i64,
    pub outcome: String,
    pub measured_at: Timestamp,
}

pub fn hours_ago(hours: i64) -> Timestamp {
    (laravel::now() - hours.hours()).timestamp()
}

/// Per-endpoint aggregates of a user's probe samples since `since`.
pub async fn summaries(user_id: u64, since: Timestamp) -> laravel::Result<Vec<Summary>> {
    let user = user_id as i64;

    db::query!(
        "SELECT endpoint_id,
                COUNT(*) AS total,
                COUNT(*) FILTER (WHERE outcome = 'ok') AS ok,
                COUNT(*) FILTER (WHERE outcome = 'rate_limited') AS rate_limited,
                percentile_cont(0.5) WITHIN GROUP (ORDER BY ttft_ms) AS ttft_p50,
                percentile_cont(0.95) WITHIN GROUP (ORDER BY ttft_ms) AS ttft_p95,
                percentile_cont(0.99) WITHIN GROUP (ORDER BY ttft_ms) AS ttft_p99,
                percentile_cont(0.5) WITHIN GROUP (ORDER BY e2e_ms) FILTER (WHERE outcome = 'ok') AS e2e_p50,
                percentile_cont(0.95) WITHIN GROUP (ORDER BY e2e_ms) FILTER (WHERE outcome = 'ok') AS e2e_p95,
                percentile_cont(0.99) WITHIN GROUP (ORDER BY e2e_ms) FILTER (WHERE outcome = 'ok') AS e2e_p99,
                AVG(tpot_ms)::float8 AS tpot,
                percentile_cont(0.95) WITHIN GROUP (ORDER BY itl_p95_ms) AS itl_p95,
                AVG(tokens_per_second)::float8 AS tokens_per_second,
                COALESCE(SUM(cost), 0)::float8 AS cost
           FROM samples
          WHERE user_id = {user} AND measured_at >= {since} AND benchmark_id IS NULL
          GROUP BY endpoint_id"
    )
    .select_as::<Summary>()
    .await
}

/// TTFT percentiles in fixed buckets. `endpoint_id` narrows to one endpoint.
pub async fn ttft_series(
    user_id: u64,
    endpoint_id: Option<u64>,
    since: Timestamp,
    bucket_seconds: i64,
) -> laravel::Result<Vec<Point>> {
    let user = user_id as i64;
    let endpoint = endpoint_id.map_or(0, |id| id as i64);

    db::query!(
        "SELECT to_timestamp(floor(extract(epoch FROM measured_at) / {bucket_seconds}) * {bucket_seconds}) AS at,
                percentile_cont(0.5) WITHIN GROUP (ORDER BY ttft_ms) AS p50,
                percentile_cont(0.95) WITHIN GROUP (ORDER BY ttft_ms) AS p95,
                percentile_cont(0.99) WITHIN GROUP (ORDER BY ttft_ms) AS p99,
                COUNT(*) AS total,
                COUNT(*) FILTER (WHERE outcome = 'ok') AS ok,
                COALESCE(SUM(cost), 0)::float8 AS cost
           FROM samples
          WHERE user_id = {user} AND measured_at >= {since} AND benchmark_id IS NULL
            AND ({endpoint} = 0 OR endpoint_id = {endpoint})
          GROUP BY 1
          ORDER BY 1"
    )
    .select_as::<Point>()
    .await
}

/// The latest `limit` probe outcomes of each of a user's endpoints.
pub async fn heartbeats(user_id: u64, limit: i64) -> laravel::Result<Vec<Beat>> {
    let user = user_id as i64;

    db::query!(
        "SELECT endpoint_id, outcome, measured_at
           FROM (SELECT endpoint_id, outcome, measured_at,
                        ROW_NUMBER() OVER (PARTITION BY endpoint_id ORDER BY measured_at DESC, id DESC) AS position
                   FROM samples
                  WHERE user_id = {user} AND benchmark_id IS NULL) recent
          WHERE position <= {limit}
          ORDER BY endpoint_id, measured_at"
    )
    .select_as::<Beat>()
    .await
}

/// Median TTFT for one hour of one weekday (0 = Monday), in UTC.
#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct HeatCell {
    pub weekday: i32,
    pub hour: i32,
    pub ttft: Option<f64>,
    pub total: i64,
}

/// One day of estimated spend, split by what caused it.
#[derive(Clone, Debug, Serialize, db::FromRow)]
pub struct DaySpend {
    pub day: Timestamp,
    pub probes: f64,
    pub benchmarks: f64,
}

pub fn days_ago(days: i64) -> Timestamp {
    (laravel::now() - days.days()).timestamp()
}

/// End-to-end latency percentiles of successful probes in fixed buckets.
pub async fn e2e_series(
    user_id: u64,
    endpoint_id: Option<u64>,
    since: Timestamp,
    bucket_seconds: i64,
) -> laravel::Result<Vec<Point>> {
    let user = user_id as i64;
    let endpoint = endpoint_id.map_or(0, |id| id as i64);

    db::query!(
        "SELECT to_timestamp(floor(extract(epoch FROM measured_at) / {bucket_seconds}) * {bucket_seconds}) AS at,
                percentile_cont(0.5) WITHIN GROUP (ORDER BY e2e_ms) FILTER (WHERE outcome = 'ok') AS p50,
                percentile_cont(0.95) WITHIN GROUP (ORDER BY e2e_ms) FILTER (WHERE outcome = 'ok') AS p95,
                percentile_cont(0.99) WITHIN GROUP (ORDER BY e2e_ms) FILTER (WHERE outcome = 'ok') AS p99,
                COUNT(*) AS total,
                COUNT(*) FILTER (WHERE outcome = 'ok') AS ok,
                COALESCE(SUM(cost), 0)::float8 AS cost
           FROM samples
          WHERE user_id = {user} AND measured_at >= {since} AND benchmark_id IS NULL
            AND ({endpoint} = 0 OR endpoint_id = {endpoint})
          GROUP BY 1
          ORDER BY 1"
    )
    .select_as::<Point>()
    .await
}

/// Median TTFT by weekday and hour of day (UTC), to show when an endpoint is slow.
pub async fn ttft_heatmap(user_id: u64, endpoint_id: Option<u64>, since: Timestamp) -> laravel::Result<Vec<HeatCell>> {
    let user = user_id as i64;
    let endpoint = endpoint_id.map_or(0, |id| id as i64);

    db::query!(
        "SELECT (extract(isodow FROM measured_at AT TIME ZONE 'UTC')::int - 1) AS weekday,
                extract(hour FROM measured_at AT TIME ZONE 'UTC')::int AS hour,
                percentile_cont(0.5) WITHIN GROUP (ORDER BY ttft_ms) AS ttft,
                COUNT(*) AS total
           FROM samples
          WHERE user_id = {user} AND measured_at >= {since} AND benchmark_id IS NULL AND outcome = 'ok'
            AND ({endpoint} = 0 OR endpoint_id = {endpoint})
          GROUP BY 1, 2"
    )
    .select_as::<HeatCell>()
    .await
}

/// Estimated spend per UTC day, probes and benchmarks apart.
pub async fn daily_spend(user_id: u64, endpoint_id: Option<u64>, since: Timestamp) -> laravel::Result<Vec<DaySpend>> {
    let user = user_id as i64;
    let endpoint = endpoint_id.map_or(0, |id| id as i64);

    db::query!(
        "SELECT date_trunc('day', measured_at AT TIME ZONE 'UTC') AT TIME ZONE 'UTC' AS day,
                COALESCE(SUM(cost) FILTER (WHERE benchmark_id IS NULL), 0)::float8 AS probes,
                COALESCE(SUM(cost) FILTER (WHERE benchmark_id IS NOT NULL), 0)::float8 AS benchmarks
           FROM samples
          WHERE user_id = {user} AND measured_at >= {since}
            AND ({endpoint} = 0 OR endpoint_id = {endpoint})
          GROUP BY 1
          ORDER BY 1"
    )
    .select_as::<DaySpend>()
    .await
}

/// Delete samples older than `days`. Returns how many rows went.
pub async fn prune(days: i64) -> laravel::Result<u64> {
    let cutoff = days_ago(days);

    db::query!("DELETE FROM samples WHERE measured_at < {cutoff}")
        .delete()
        .await
}
