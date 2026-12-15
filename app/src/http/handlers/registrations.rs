use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::{overview, sessions};
use crate::models::{SignupMode, User, UserStatus};

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, min_length(12), confirmed)]
    password: Password,
}

pub async fn create() -> laravel::Result<Page> {
    let signup_mode = open_signup_mode().await?;

    Ok(inertia::render("auth/Register", props! { signupMode => signup_mode }))
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    let needs_approval = open_signup_mode().await? == SignupMode::Approval;

    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
        status: if needs_approval {
            UserStatus::Pending
        } else {
            UserStatus::Active
        },
    })
    .await?;

    if needs_approval {
        return Ok(redirect!(sessions::create).with(
            "status",
            "Your account was created. An admin needs to approve it before you can sign in.",
        ));
    }

    auth.login(&user).await?;

    Ok(redirect!(overview::show))
}

/// Public sign-up exists only when an admin has switched it on.
async fn open_signup_mode() -> laravel::Result<SignupMode> {
    match SignupMode::current().await? {
        SignupMode::Invite => laravel::abort!(404),
        mode => Ok(mode),
    }
}
