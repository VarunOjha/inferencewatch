//! The read-only JSON API under `/api/v1`. Its contract is `public/openapi.yaml`.

use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Benchmark, Endpoint, Incident, Sample, User};
use crate::services::metrics;

#[laravel::query]
pub struct Window {
    #[default = 24]
    #[validate(min_value(1), max_value(2_160))]
    hours: i64,
}

#[laravel::query]
pub struct Page {
    #[default = 100]
    #[validate(min_value(1), max_value(1_000))]
    limit: u64,
}

pub async fn endpoints(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let endpoints = Endpoint::query()
        .filter(Endpoint::user_id.eq(user.id))
        .order_by(Endpoint::id.asc())
        .get()
        .await?;

    Ok(Json(json!({ "data": endpoints })))
}

pub async fn endpoint(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "data": Endpoint::owned(&user, id).await? })))
}

/// Aggregates over the window. Timings are measured; `cost` is estimated.
pub async fn summary(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Query(window): Query<Window>,
) -> laravel::Result<Json<Value>> {
    let endpoint = Endpoint::owned(&user, id).await?;
    let summary = metrics::summaries(user.id, metrics::hours_ago(window.hours))
        .await?
        .into_iter()
        .find(|summary| summary.endpoint_id == endpoint.id as i64);

    Ok(Json(json!({ "data": summary, "window_hours": window.hours })))
}

pub async fn samples(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    Query(page): Query<Page>,
) -> laravel::Result<Json<Value>> {
    let endpoint = Endpoint::owned(&user, id).await?;
    let samples = Sample::query()
        .filter(Sample::endpoint_id.eq(endpoint.id) & Sample::benchmark_id.is_null())
        .order_by(Sample::measured_at.desc())
        .limit(page.limit)
        .get()
        .await?;

    Ok(Json(json!({ "data": samples })))
}

pub async fn benchmarks(
    Authenticated(user): Authenticated<User>,
    Query(page): Query<Page>,
) -> laravel::Result<Json<Value>> {
    let benchmarks = Benchmark::query()
        .filter(Benchmark::user_id.eq(user.id))
        .order_by(Benchmark::id.desc())
        .limit(page.limit)
        .get()
        .await?;

    Ok(Json(json!({ "data": benchmarks })))
}

pub async fn benchmark(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "data": Benchmark::owned(&user, id).await? })))
}

pub async fn incidents(
    Authenticated(user): Authenticated<User>,
    Query(page): Query<Page>,
) -> laravel::Result<Json<Value>> {
    let incidents = Incident::query()
        .filter(Incident::user_id.eq(user.id))
        .order_by(Incident::opened_at.desc())
        .limit(page.limit)
        .get()
        .await?;

    Ok(Json(json!({ "data": incidents })))
}
