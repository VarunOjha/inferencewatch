use laravel::model::{create, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::config::instance::Instance;

#[model]
pub struct Setting {
    pub id: u64,
    pub key: String,
    pub value: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Setting {
    const PROBES_PAUSED: &'static str = "probes_paused";

    const RETENTION_DAYS: &'static str = "retention_days";
    pub const DEFAULT_RETENTION_DAYS: i64 = 90;

    /// How long raw measurements are kept before the nightly prune deletes them.
    pub async fn retention_days() -> laravel::Result<i64> {
        let saved = Setting::query()
            .filter(Setting::key.eq(Self::RETENTION_DAYS))
            .first()
            .await?;

        Ok(saved
            .and_then(|setting| setting.value.parse().ok())
            .unwrap_or(Self::DEFAULT_RETENTION_DAYS))
    }

    pub async fn keep_samples_for(days: i64) -> laravel::Result<()> {
        match Setting::query()
            .filter(Setting::key.eq(Self::RETENTION_DAYS))
            .first()
            .await?
        {
            Some(mut setting) => {
                update!(setting {
                    value: days.to_string()
                })
                .await?;
            }
            None => {
                create!(Setting {
                    key: Self::RETENTION_DAYS,
                    value: days.to_string()
                })
                .await?;
            }
        }

        Ok(())
    }

    /// The admin's instance-wide kill switch: nothing is sent to any provider while it is on.
    pub async fn probes_paused() -> laravel::Result<bool> {
        let saved = Setting::query()
            .filter(Setting::key.eq(Self::PROBES_PAUSED))
            .first()
            .await?;

        Ok(saved.is_some_and(|setting| setting.value == "true"))
    }

    pub async fn pause_probes(paused: bool) -> laravel::Result<()> {
        let value = if paused { "true" } else { "false" };

        match Setting::query()
            .filter(Setting::key.eq(Self::PROBES_PAUSED))
            .first()
            .await?
        {
            Some(mut setting) => {
                update!(setting { value }).await?;
            }
            None => {
                create!(Setting {
                    key: Self::PROBES_PAUSED,
                    value
                })
                .await?;
            }
        }

        Ok(())
    }
}

/// Who may create an account on this instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SignupMode {
    Invite,
    Approval,
    Open,
}

impl SignupMode {
    const KEY: &'static str = "signup_mode";

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "invite" => Some(Self::Invite),
            "approval" => Some(Self::Approval),
            "open" => Some(Self::Open),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Invite => "invite",
            Self::Approval => "approval",
            Self::Open => "open",
        }
    }

    /// The admin's saved choice, or `IW_SIGNUP_MODE` until one is saved.
    pub async fn current() -> laravel::Result<Self> {
        let saved = Setting::query().filter(Setting::key.eq(Self::KEY)).first().await?;

        if let Some(mode) = saved.and_then(|setting| Self::parse(&setting.value)) {
            return Ok(mode);
        }

        let config = laravel::config();
        let configured = &config.section::<Instance>().signup_mode;

        Ok(Self::parse(configured).unwrap_or(Self::Invite))
    }

    pub async fn save(self) -> laravel::Result<()> {
        match Setting::query().filter(Setting::key.eq(Self::KEY)).first().await? {
            Some(mut setting) => {
                update!(setting { value: self.as_str() }).await?;
            }
            None => {
                create!(Setting {
                    key: Self::KEY,
                    value: self.as_str()
                })
                .await?;
            }
        }

        Ok(())
    }
}
