use laravel::inertia::{self, HttpResponse, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    pub name: String,
}

pub async fn show() -> Page {
    inertia::render("settings/Profile", props! {})
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<HttpResponse> {
    update!(user { ..form }).await?;

    Ok(inertia.flash("toast", "Profile saved.").back())
}
