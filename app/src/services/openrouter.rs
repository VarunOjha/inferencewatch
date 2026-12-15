//! Calls to OpenRouter's own API (catalog and key check), not inference.

use laravel::cache;
use laravel::http::client;
use laravel::time::ToSpan;
use serde::{Deserialize, Serialize};

use crate::models::Provider;

/// One model from the public catalog, with prices in USD per million tokens.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogModel {
    pub id: String,
    pub name: String,
    pub context_length: Option<u64>,
    pub input_price: Option<f64>,
    pub output_price: Option<f64>,
}

#[derive(Deserialize)]
struct ModelsResponse {
    data: Vec<RawModel>,
}

#[derive(Deserialize)]
struct RawModel {
    id: String,
    name: Option<String>,
    context_length: Option<u64>,
    pricing: Option<RawPricing>,
}

#[derive(Deserialize)]
struct RawPricing {
    prompt: Option<String>,
    completion: Option<String>,
}

/// The model catalog, cached for an hour. Prices are provider-reported.
pub async fn catalog() -> laravel::Result<Vec<CatalogModel>> {
    cache::remember("openrouter:catalog", 1.hour(), async || {
        let response: ModelsResponse = client::get(format!("{}/models", Provider::OPENROUTER_BASE_URL))
            .timeout(15.seconds())
            .await?
            .json()?;

        Ok(response.data.into_iter().map(CatalogModel::from).collect::<Vec<_>>())
    })
    .await
}

pub async fn find(model: &str) -> laravel::Result<Option<CatalogModel>> {
    Ok(catalog().await?.into_iter().find(|entry| entry.id == model))
}

/// Whether OpenRouter accepts the key. Costs nothing.
pub async fn key_is_valid(key: &str) -> laravel::Result<bool> {
    let response = client::get(format!("{}/key", Provider::OPENROUTER_BASE_URL))
        .token(key)
        .timeout(15.seconds())
        .await?;

    Ok(response.successful())
}

impl From<RawModel> for CatalogModel {
    fn from(raw: RawModel) -> Self {
        let per_million = |price: Option<String>| {
            price
                .and_then(|value| value.parse::<f64>().ok())
                .map(|usd| usd * 1_000_000.0)
        };
        let (input, output) = raw
            .pricing
            .map(|pricing| (pricing.prompt, pricing.completion))
            .unwrap_or((None, None));

        Self {
            name: raw.name.unwrap_or_else(|| raw.id.clone()),
            id: raw.id,
            context_length: raw.context_length,
            input_price: per_million(input),
            output_price: per_million(output),
        }
    }
}
