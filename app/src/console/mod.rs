mod admin;

use laravel::schedule::{self, Schedule};

use crate::actions;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .call(queue_due_probes)
        .name("probes:queue-due")
        .every_minute()
        .without_overlapping();
}

async fn queue_due_probes() -> laravel::Result<()> {
    let queued = actions::probes::dispatch_due().await?;

    if queued > 0 {
        tracing::info!(queued, "queued due probes");
    }

    Ok(())
}
