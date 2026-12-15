use laravel::inertia::{self, HttpResponse, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Setting, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSafeguards {
    #[serde(default)]
    probes_paused: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct InstancePause {
    #[serde(default)]
    paused: bool,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "settings/Safeguards",
        props! {
            probesPaused => user.probes_paused,
            instancePaused => Setting::probes_paused().await?,
        },
    ))
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<UpdateSafeguards>,
) -> laravel::Result<HttpResponse> {
    update!(user {
        probes_paused: form.probes_paused
    })
    .await?;

    let message = if form.probes_paused {
        "Your probes are paused."
    } else {
        "Your probes are running again."
    };

    Ok(inertia.flash("toast", message).back())
}

/// The admin's instance-wide kill switch.
pub async fn pause_instance(inertia: Inertia, Valid(form): Valid<InstancePause>) -> laravel::Result<HttpResponse> {
    Setting::pause_probes(form.paused).await?;

    let message = if form.paused {
        "All probes on this instance are paused."
    } else {
        "Probes resumed for this instance."
    };

    Ok(inertia.flash("toast", message).back())
}
