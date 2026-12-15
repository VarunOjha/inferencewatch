use laravel::http::client;
use laravel::queue::{Queueable, job};
use laravel::time::ToSpan;
use serde_json::json;

use crate::models::{Endpoint, Incident, User};

/// Posts one incident event to the owner's webhook, if they set one.
#[derive(Queueable)]
pub struct DeliverWebhook {
    pub incident_id: u64,
    pub event: String,
}

#[job(tries = 3, backoff = [10.seconds(), 1.minutes()])]
impl DeliverWebhook {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(incident) = Incident::find(self.incident_id).await? else {
            return Ok(());
        };
        let Some(url) = User::find(incident.user_id).await?.and_then(|user| user.webhook_url) else {
            return Ok(());
        };
        let endpoint = Endpoint::find(incident.endpoint_id).await?;

        let payload = json!({
            "event": self.event,
            "incident": {
                "id": incident.id,
                "kind": incident.kind,
                "title": incident.title,
                "detail": incident.detail,
                "opened_at": incident.opened_at,
                "resolved_at": incident.resolved_at,
            },
            "endpoint": endpoint.map(|endpoint| json!({
                "id": endpoint.id,
                "name": endpoint.name,
                "model": endpoint.model,
                "status": endpoint.status,
            })),
            "source": "inferencewatch",
        });

        let response = client::post(&url).timeout(10.seconds()).json(&payload).await?;

        if response.failed() {
            return Err(laravel::Error::msg(format!("webhook answered {}", response.status())));
        }

        Ok(())
    }
}
