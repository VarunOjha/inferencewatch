use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IncidentKind {
    Down,
    RateLimited,
    TtftRegression,
    Budget,
}

/// Something went wrong with an endpoint and has not yet (or has since) recovered.
#[model]
pub struct Incident {
    pub id: u64,
    pub user_id: u64,
    pub endpoint_id: u64,
    pub kind: IncidentKind,
    pub title: String,
    pub detail: String,
    pub opened_at: Timestamp,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Incident {
    pub async fn open_for(endpoint_id: u64, kind: IncidentKind) -> laravel::Result<Option<Incident>> {
        Incident::query()
            .filter(Incident::endpoint_id.eq(endpoint_id) & Incident::kind.eq(kind) & Incident::resolved_at.is_null())
            .first()
            .await
    }
}
