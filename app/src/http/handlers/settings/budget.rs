use laravel::inertia::{self, HttpResponse, Inertia, Page, props};
use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::actions::probes::amount;
use crate::models::{Setting, User};
use crate::services::spend;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateBudget {
    #[validate(required, min_value(0), max_value(100_000))]
    monthly_budget: Decimal,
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
        "settings/Budget",
        props! {
            monthlyBudget => amount(&user.monthly_budget),
            probesPaused => user.probes_paused,
            instancePaused => Setting::probes_paused().await?,
            spend => props! {
                today => spend::user_today(&user).await?,
                month => spend::user_month(&user).await?,
            },
        },
    ))
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<UpdateBudget>,
) -> laravel::Result<HttpResponse> {
    update!(user {
        monthly_budget: form.monthly_budget,
        probes_paused: form.probes_paused
    })
    .await?;

    Ok(inertia.flash("toast", "Budget and safeguards saved.").back())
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
