mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::ToSpan;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::http::handlers::sessions;
use crate::models::User;

/// Signs out anyone whose account stopped being active, and records activity.
#[middleware]
pub async fn ensure_active(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(mut user) = auth.user().await? {
        if !user.is_active() {
            auth.logout().await?;

            return Ok(redirect!(sessions::create)
                .with("status", "This account is no longer active.")
                .into_response());
        }

        let stale = user
            .last_seen_at
            .is_none_or(|seen| seen < (laravel::now() - 5.minutes()).timestamp());

        if stale {
            update!(user {
                last_seen_at: laravel::now()
            })
            .await?;
        }
    }

    Ok(next.run(request).await)
}

/// Lets only admins through; everyone else gets a 403.
#[middleware]
pub async fn require_admin(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    match auth.user().await? {
        Some(user) if user.is_admin() => Ok(next.run(request).await),
        _ => laravel::abort!(403),
    }
}
