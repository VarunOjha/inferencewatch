//! Calls to OpenRouter's own API, not inference.

use laravel::http::client;
use laravel::time::ToSpan;

use crate::models::Provider;

/// Whether OpenRouter accepts the key. Costs nothing.
pub async fn key_is_valid(key: &str) -> laravel::Result<bool> {
    let response = client::get(format!("{}/key", Provider::OPENROUTER_BASE_URL))
        .token(key)
        .timeout(15.seconds())
        .await?;

    Ok(response.successful())
}
