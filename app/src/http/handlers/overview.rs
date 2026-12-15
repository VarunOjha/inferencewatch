use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::probes::amount;
use crate::models::{Endpoint, Incident, Setting, User};
use crate::services::{metrics, spend};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let since = metrics::hours_ago(24);

    let endpoints = Endpoint::query()
        .filter(Endpoint::user_id.eq(user.id))
        .order_by(Endpoint::created_at.asc())
        .get()
        .await?;
    let summaries = metrics::summaries(user.id, since).await?;
    let series = metrics::ttft_series(user.id, None, since, 1_200).await?;
    let beats = metrics::heartbeats(user.id, 60).await?;
    let incidents = Incident::query()
        .filter(Incident::user_id.eq(user.id))
        .order_by(Incident::opened_at.desc())
        .limit(6)
        .get()
        .await?;

    Ok(inertia::render(
        "Overview",
        props! {
            endpoints,
            summaries,
            series,
            beats,
            incidents,
            spend => props! {
                today => spend::user_today(&user).await?,
                month => spend::user_month(&user).await?,
                monthlyBudget => amount(&user.monthly_budget),
            },
            paused => props! {
                instance => Setting::probes_paused().await?,
                user => user.probes_paused,
            },
        },
    ))
}
