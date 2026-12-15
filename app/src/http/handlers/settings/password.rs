use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{HttpResponse, Inertia};
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, min_length(12), confirmed)]
    password: Password,
}

pub async fn update(
    auth: Auth<User>,
    inertia: Inertia,
    Valid(form): Valid<UpdatePassword>,
) -> laravel::Result<HttpResponse> {
    auth.update_password(&form.password).await?;

    Ok(inertia
        .flash("toast", "Password changed. Other devices were signed out.")
        .back())
}
