mod admin;

use laravel::schedule::{self, Schedule};

use crate::actions;
use crate::models::Setting;
use crate::services::metrics;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .call(queue_due_probes)
        .name("probes:queue-due")
        .every_minute()
        .without_overlapping();
    schedule
        .call(prune_old_samples)
        .name("samples:prune")
        .daily_at("03:30")
        .without_overlapping();
}

async fn queue_due_probes() -> laravel::Result<()> {
    let queued = actions::probes::dispatch_due().await?;

    if queued > 0 {
        tracing::info!(queued, "queued due probes");
    }

    Ok(())
}

async fn prune_old_samples() -> laravel::Result<()> {
    let days = Setting::retention_days().await?;
    let deleted = metrics::prune(days).await?;

    tracing::info!(deleted, days, "pruned old samples");

    Ok(())
}
