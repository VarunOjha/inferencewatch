use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::ToSpan;

use crate::models::{ApiToken, User};

/// Authenticates `/api/v1` requests by bearer token. Disabled accounts are refused.
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        let Some(mut token) = ApiToken::first_where(ApiToken::token_hash.eq(ApiToken::hash(token))).await? else {
            return Ok(None);
        };

        let stale = token
            .last_used_at
            .is_none_or(|used| used < (laravel::now() - 1.minutes()).timestamp());

        if stale {
            update!(token {
                last_used_at: laravel::now()
            })
            .await?;
        }

        Ok(User::find(token.user_id).await?.filter(User::is_active))
    }
}
