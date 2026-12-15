use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Endpoint, Incident, User};
use crate::services::metrics;

#[laravel::query]
pub struct Filters {
    endpoint: Option<u64>,
    #[default = 30]
    #[validate(min_value(1), max_value(365))]
    days: i64,
}

/// Long-range trends for one endpoint or all of them.
pub async fn show(Authenticated(user): Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let endpoints = Endpoint::query()
        .filter(Endpoint::user_id.eq(user.id))
        .order_by(Endpoint::name.asc())
        .get()
        .await?;

    // An id that is not the user's simply selects nothing, so it cannot leak another user's data...
    let selected = filters
        .endpoint
        .filter(|id| endpoints.iter().any(|endpoint| endpoint.id == *id));
    let since = metrics::days_ago(filters.days);
    let bucket = if filters.days <= 7 { 3_600 } else { 86_400 };

    let mut incidents = Incident::query().filter(Incident::user_id.eq(user.id) & Incident::opened_at.ge(since));

    if let Some(id) = selected {
        incidents = incidents.filter(Incident::endpoint_id.eq(id));
    }

    Ok(inertia::render(
        "Analytics",
        props! {
            endpoints,
            selected,
            days => filters.days,
            bucketSeconds => bucket,
            latency => metrics::e2e_series(user.id, selected, since, bucket).await?,
            heatmap => metrics::ttft_heatmap(user.id, selected, since).await?,
            spend => metrics::daily_spend(user.id, selected, since).await?,
            incidents => incidents.order_by(Incident::opened_at.desc()).limit(50).get().await?,
        },
    ))
}
