use laravel::inertia::{HttpResponse, Inertia};
use laravel::prelude::*;

use crate::models::SignupMode;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSignupPolicy {
    #[validate(required)]
    mode: SignupMode,
}

pub async fn update(inertia: Inertia, Valid(form): Valid<UpdateSignupPolicy>) -> laravel::Result<HttpResponse> {
    form.mode.save().await?;

    Ok(inertia.flash("toast", "Sign-up policy saved.").back())
}
