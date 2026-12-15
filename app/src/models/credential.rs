use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Provider {
    Openrouter,
    OpenaiCompatible,
}

impl Provider {
    pub const OPENROUTER_BASE_URL: &'static str = "https://openrouter.ai/api/v1";

    pub fn label(self) -> &'static str {
        match self {
            Self::Openrouter => "OpenRouter",
            Self::OpenaiCompatible => "OpenAI-compatible",
        }
    }
}

/// A provider API key. The secret is encrypted at rest and never serialized.
#[model]
pub struct Credential {
    pub id: u64,
    pub user_id: u64,
    pub provider: Provider,
    pub label: String,
    #[serde(skip)]
    pub secret: Encrypted<String>,
    pub last_four: String,
    pub last_used_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Credential {
    pub async fn owned(user: &User, id: u64) -> laravel::Result<Credential> {
        Credential::query()
            .filter(Credential::id.eq(id) & Credential::user_id.eq(user.id))
            .first_or_fail()
            .await
    }

    pub fn last_four_of(secret: &str) -> String {
        let characters: Vec<char> = secret.chars().collect();

        characters[characters.len().saturating_sub(4)..].iter().collect()
    }
}
