use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::Role;

#[model]
pub struct Invite {
    pub id: u64,
    pub email: String,
    #[default]
    pub role: Role,
    #[serde(skip)]
    pub token_hash: String,
    #[serde(skip)]
    pub token: Encrypted<String>,
    pub invited_by_id: u64,
    pub expires_at: Timestamp,
    pub accepted_at: Option<Timestamp>,
    pub revoked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Invite {
    pub fn hash_token(token: &str) -> String {
        Sha256::digest(token.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    pub async fn find_by_token(token: &str) -> laravel::Result<Option<Invite>> {
        Invite::query()
            .filter(Invite::token_hash.eq(Invite::hash_token(token)))
            .first()
            .await
    }

    pub fn is_open(&self) -> bool {
        self.accepted_at.is_none() && self.revoked_at.is_none() && self.expires_at > laravel::now().timestamp()
    }
}
