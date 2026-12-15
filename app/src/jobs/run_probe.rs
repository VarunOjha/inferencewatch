use laravel::queue::{Queueable, job};

use crate::actions;
use crate::models::Endpoint;

/// Probes one endpoint. Scheduled probes respect the endpoint's on/off switch; a manual one does not.
#[derive(Queueable)]
pub struct RunProbe {
    pub endpoint_id: u64,
    pub manual: bool,
}

#[job]
impl RunProbe {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(mut endpoint) = Endpoint::find(self.endpoint_id).await? else {
            return Ok(());
        };

        if !self.manual && !endpoint.probe_enabled {
            return Ok(());
        }

        if let Err(blocked) = actions::probes::run(&mut endpoint).await? {
            tracing::info!(endpoint.id = endpoint.id, reason = ?blocked, "probe skipped");
        }

        Ok(())
    }
}
