use laravel::inertia::{self, HttpResponse, Inertia, Page, props};
use laravel::prelude::*;

use crate::models::Setting;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateRetention {
    #[validate(required, min_value(1), max_value(3_650))]
    days: i64,
}

pub async fn show() -> laravel::Result<Page> {
    Ok(inertia::render(
        "settings/Retention",
        props! { days => Setting::retention_days().await? },
    ))
}

pub async fn update(inertia: Inertia, Valid(form): Valid<UpdateRetention>) -> laravel::Result<HttpResponse> {
    Setting::keep_samples_for(form.days).await?;

    Ok(inertia
        .flash(
            "toast",
            format!("Measurements older than {} days are deleted nightly.", form.days),
        )
        .back())
}
