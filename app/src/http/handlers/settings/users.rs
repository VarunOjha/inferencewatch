use laravel::inertia::{self, HttpResponse, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Invite, Role, SignupMode, User, UserStatus};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PendingInvite {
    id: u64,
    email: String,
    role: Role,
    url: String,
    expires_at: laravel::time::Timestamp,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUser {
    #[validate(required)]
    role: Role,
}

pub async fn index() -> laravel::Result<Page> {
    let users = User::query().order_by(User::created_at.asc()).get().await?;
    let invites = pending_invites().await?;
    let signup_mode = SignupMode::current().await?;

    Ok(inertia::render(
        "settings/Users",
        props! { users, invites, signupMode => signup_mode },
    ))
}

pub async fn update(
    Authenticated(admin): Authenticated<User>,
    mut user: User,
    inertia: Inertia,
    Valid(form): Valid<UpdateUser>,
) -> laravel::Result<HttpResponse> {
    if user.id == admin.id {
        invalid!(role => "You cannot change your own role.");
    }

    update!(user { role: form.role }).await?;

    Ok(inertia
        .flash("toast", format!("{} is now {}.", user.name, role_label(user.role)))
        .back())
}

pub async fn destroy(
    Authenticated(admin): Authenticated<User>,
    user: User,
    inertia: Inertia,
) -> laravel::Result<HttpResponse> {
    if user.id == admin.id {
        laravel::abort!(422, "You cannot remove your own account.");
    }

    let name = user.name.clone();
    user.delete().await?;

    Ok(inertia.flash("toast", format!("{name} was removed.")).back())
}

/// Approve a user who registered while sign-up needs approval.
pub async fn approve(mut user: User, inertia: Inertia) -> laravel::Result<HttpResponse> {
    if user.status == UserStatus::Pending {
        update!(user {
            status: UserStatus::Active
        })
        .await?;
    }

    Ok(inertia.flash("toast", format!("{} can now sign in.", user.name)).back())
}

async fn pending_invites() -> laravel::Result<Vec<PendingInvite>> {
    let invites = Invite::query()
        .filter(Invite::accepted_at.is_null() & Invite::revoked_at.is_null() & Invite::expires_at.gt(laravel::now()))
        .order_by(Invite::created_at.desc())
        .get()
        .await?;

    invites
        .into_iter()
        .map(|invite| {
            Ok(PendingInvite {
                id: invite.id,
                url: route!(crate::http::handlers::invitations::show, invite.token.as_str())?,
                email: invite.email,
                role: invite.role,
                expires_at: invite.expires_at,
            })
        })
        .collect()
}

fn role_label(role: Role) -> &'static str {
    match role {
        Role::Admin => "an admin",
        Role::Member => "a member",
    }
}
