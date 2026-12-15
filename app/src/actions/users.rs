use laravel::hash::Password;
use laravel::model::{create, update};
use laravel::time::ToSpan;

use crate::models::{Invite, Role, User, UserStatus};

pub const INVITE_TOKEN_LENGTH: usize = 48;

/// Create a single-use invite and return it with its plain token.
pub async fn invite(email: &str, role: Role, days: i64, invited_by: &User) -> laravel::Result<Invite> {
    let token = laravel::str::random(INVITE_TOKEN_LENGTH);

    create!(Invite {
        email,
        role,
        token_hash: Invite::hash_token(&token),
        token: token,
        invited_by_id: invited_by.id,
        expires_at: laravel::now() + days.days(),
    })
    .await
}

/// Register the invited person and close the invite.
pub async fn accept_invite(mut invite: Invite, name: &str, password: &Password) -> laravel::Result<User> {
    let user = create!(User {
        name,
        email: &invite.email,
        email_verified_at: laravel::now(),
        password,
        role: invite.role,
        status: UserStatus::Active,
    })
    .await?;

    update!(invite {
        accepted_at: laravel::now()
    })
    .await?;

    Ok(user)
}
