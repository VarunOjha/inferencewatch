use laravel::http::client;
use laravel::inertia::{self, HttpResponse, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::incidents::REGRESSION_FACTOR;
use crate::models::{Incident, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateWebhook {
    #[validate(max_length(2000))]
    webhook_url: Option<String>,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let incidents = Incident::query()
        .filter(Incident::user_id.eq(user.id))
        .order_by(Incident::opened_at.desc())
        .limit(30)
        .get()
        .await?;

    Ok(inertia::render(
        "settings/Alerts",
        props! {
            incidents,
            webhookUrl => user.webhook_url,
            regressionPercent => ((REGRESSION_FACTOR - 1.0) * 100.0).round(),
        },
    ))
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<UpdateWebhook>,
) -> laravel::Result<HttpResponse> {
    let url = form.webhook_url.as_deref().map(str::trim).filter(|url| !url.is_empty());

    if url.is_some_and(|url| !(url.starts_with("https://") || url.starts_with("http://"))) {
        invalid!(webhook_url => "Enter a URL starting with http:// or https://.");
    }

    update!(user {
        webhook_url: url.map(str::to_owned)
    })
    .await?;

    Ok(inertia
        .flash(
            "toast",
            if url.is_some() {
                "Webhook saved."
            } else {
                "Webhook removed."
            },
        )
        .back())
}

/// Send a sample payload so the user can check their receiver.
pub async fn test(Authenticated(user): Authenticated<User>, inertia: Inertia) -> laravel::Result<HttpResponse> {
    let Some(url) = user.webhook_url else {
        return Ok(inertia.flash("toast", "Save a webhook URL first.").back());
    };

    let payload = json!({
        "event": "webhook.test",
        "incident": null,
        "endpoint": null,
        "source": "inferencewatch",
    });

    let message = match client::post(&url).timeout(10.seconds()).json(&payload).await {
        Ok(response) if response.successful() => {
            format!("Test delivered: the receiver answered {}.", response.status())
        }
        Ok(response) => format!("The receiver answered {}.", response.status()),
        Err(_) => "The webhook could not be reached.".to_owned(),
    };

    Ok(inertia.flash("toast", message).back())
}
