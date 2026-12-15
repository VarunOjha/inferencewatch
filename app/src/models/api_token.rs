use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::Invite;

/// A read-only API token. Only its SHA-256 hash is stored.
#[model]
pub struct ApiToken {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token_hash: String,
    pub last_four: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ApiToken {
    pub const PREFIX: &'static str = "iw_";

    pub fn hash(token: &str) -> String {
        Invite::hash_token(token)
    }
}
