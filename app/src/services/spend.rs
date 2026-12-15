//! Estimated spend, summed from samples. Budgets are enforced against these totals.

use laravel::db;
use laravel::time::Timestamp;

use crate::models::{Endpoint, User};

pub fn start_of_today() -> laravel::Result<Timestamp> {
    Ok(laravel::now().start_of_day()?.timestamp())
}

pub fn start_of_month() -> laravel::Result<Timestamp> {
    Ok(laravel::now().first_of_month()?.start_of_day()?.timestamp())
}

pub async fn endpoint_today(endpoint: &Endpoint) -> laravel::Result<f64> {
    let since = start_of_today()?;
    let id = endpoint.id as i64;

    let total = db::query!(
        "SELECT COALESCE(SUM(cost), 0)::float8 FROM samples WHERE endpoint_id = {id} AND measured_at >= {since}"
    )
    .scalar::<f64>()
    .await?;

    Ok(total.unwrap_or(0.0))
}

pub async fn user_month(user: &User) -> laravel::Result<f64> {
    user_since(user.id, start_of_month()?).await
}

pub async fn user_today(user: &User) -> laravel::Result<f64> {
    user_since(user.id, start_of_today()?).await
}

async fn user_since(user_id: u64, since: Timestamp) -> laravel::Result<f64> {
    let id = user_id as i64;

    let total = db::query!(
        "SELECT COALESCE(SUM(cost), 0)::float8 FROM samples WHERE user_id = {id} AND measured_at >= {since}"
    )
    .scalar::<f64>()
    .await?;

    Ok(total.unwrap_or(0.0))
}
