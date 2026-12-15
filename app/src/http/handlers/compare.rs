use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Endpoint, User};
use crate::services::metrics;

#[laravel::query]
pub struct Window {
    #[default = 7]
    #[validate(min_value(1), max_value(90))]
    days: i64,
}

/// The same probe workload across the user's endpoints, side by side.
pub async fn show(Authenticated(user): Authenticated<User>, Query(window): Query<Window>) -> laravel::Result<Page> {
    let endpoints = Endpoint::query()
        .filter(Endpoint::user_id.eq(user.id))
        .order_by(Endpoint::created_at.asc())
        .get()
        .await?;
    let summaries = metrics::summaries(user.id, metrics::days_ago(window.days)).await?;

    Ok(inertia::render(
        "Compare",
        props! { endpoints, summaries, days => window.days },
    ))
}
