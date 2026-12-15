use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions;
use crate::http::handlers::overview;
use crate::models::{Invite, User};

#[laravel::input]
#[validate(anyone)]
pub struct AcceptInvite {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, min_length(12), confirmed)]
    password: Password,
}

pub async fn show(Params(token): Params<String>) -> laravel::Result<Page> {
    let Some(invite) = open_invite(&token).await? else {
        return Ok(inertia::render("auth/InviteInvalid", props! {}));
    };

    let inviter = User::find(invite.invited_by_id).await?.map(|user| user.name);

    Ok(inertia::render(
        "auth/AcceptInvite",
        props! {
            token,
            email => invite.email,
            role => invite.role,
            inviter,
            expiresAt => invite.expires_at,
        },
    ))
}

pub async fn store(
    auth: Auth<User>,
    Params(token): Params<String>,
    Valid(form): Valid<AcceptInvite>,
) -> laravel::Result<Redirect> {
    let Some(invite) = open_invite(&token).await? else {
        laravel::abort!(404);
    };

    if User::query().filter(User::email.eq(&invite.email)).exists().await? {
        invalid!(name => "An account with this email already exists. Sign in instead.");
    }

    let user = actions::users::accept_invite(invite, &form.name, &form.password).await?;

    auth.login(&user).await?;

    Ok(redirect!(overview::show))
}

async fn open_invite(token: &str) -> laravel::Result<Option<Invite>> {
    Ok(Invite::find_by_token(token).await?.filter(Invite::is_open))
}
