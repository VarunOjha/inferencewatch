use laravel::inertia::{self, HttpResponse, Inertia, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Credential, Endpoint, ProbePrompt, Provider, Sample, User};
use crate::services::{metrics, spend};

#[laravel::input]
#[validate(authenticated)]
pub struct NewEndpoint {
    #[validate(required, max_length(80))]
    name: String,
    #[validate(required)]
    provider: Provider,
    credential_id: Option<u64>,
    #[validate(max_length(255))]
    base_url: Option<String>,
    #[validate(required, max_length(255))]
    model: String,
    #[validate(required, min_value(60), max_value(86_400))]
    probe_interval_seconds: i32,
    #[validate(required)]
    probe_prompt: ProbePrompt,
    #[validate(required, min_value(1), max_value(1_024))]
    probe_max_tokens: i32,
    #[validate(required, min_value(0), max_value(1_000))]
    daily_budget: Decimal,
    #[validate(min_value(0), max_value(100_000))]
    input_price: Option<Decimal>,
    #[validate(min_value(0), max_value(100_000))]
    output_price: Option<Decimal>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditEndpoint {
    #[validate(min_value(0), max_value(100_000))]
    input_price: Option<Decimal>,
    #[validate(min_value(0), max_value(100_000))]
    output_price: Option<Decimal>,
    #[validate(required, max_length(80))]
    name: String,
    #[serde(default)]
    probe_enabled: bool,
    #[validate(required, min_value(60), max_value(86_400))]
    probe_interval_seconds: i32,
    #[validate(required)]
    probe_prompt: ProbePrompt,
    #[validate(required, min_value(1), max_value(1_024))]
    probe_max_tokens: i32,
    #[validate(required, min_value(5), max_value(300))]
    probe_timeout_seconds: i32,
    #[validate(required, min_value(0), max_value(1_000))]
    daily_budget: Decimal,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let endpoints = Endpoint::query()
        .filter(Endpoint::user_id.eq(user.id))
        .order_by(Endpoint::created_at.asc())
        .get()
        .await?;
    let summaries = metrics::summaries(user.id, metrics::hours_ago(24)).await?;
    let beats = metrics::heartbeats(user.id, 60).await?;

    Ok(inertia::render(
        "endpoints/Index",
        props! { endpoints, summaries, beats },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let credentials = Credential::query()
        .filter(Credential::user_id.eq(user.id))
        .get()
        .await?;

    Ok(inertia::render("endpoints/Create", props! { credentials }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewEndpoint>,
) -> laravel::Result<Redirect> {
    let credential = match form.credential_id {
        Some(id) => Some(Credential::owned(&user, id).await?),
        None => None,
    };

    let base_url = match form.provider {
        Provider::Openrouter => {
            let Some(credential) = &credential else {
                invalid!(credential_id => "Choose the OpenRouter credential to use.");
            };

            if credential.provider != Provider::Openrouter {
                invalid!(credential_id => "This credential is not an OpenRouter key.");
            }

            // Budgets work on prices, so a paid provider cannot be left unpriced. Free models are priced 0...
            if form.input_price.is_none() {
                invalid!(input_price => "Enter the input price per million tokens (0 for a free model).");
            }

            if form.output_price.is_none() {
                invalid!(output_price => "Enter the output price per million tokens (0 for a free model).");
            }

            Provider::OPENROUTER_BASE_URL.to_owned()
        }
        Provider::OpenaiCompatible => {
            let Some(base_url) = form.base_url.as_deref().map(str::trim).filter(|url| is_http_url(url)) else {
                invalid!(base_url => "Enter the endpoint's base URL, starting with http:// or https://.");
            };

            base_url.trim_end_matches('/').to_owned()
        }
    };

    let endpoint = create!(Endpoint {
        user_id: user.id,
        credential_id: credential.map(|credential| credential.id),
        name: &form.name,
        provider: form.provider,
        base_url,
        model: form.model.trim(),
        input_price: form.input_price,
        output_price: form.output_price,
        probe_interval_seconds: form.probe_interval_seconds,
        probe_prompt: form.probe_prompt,
        probe_max_tokens: form.probe_max_tokens,
        daily_budget: form.daily_budget,
        next_probe_at: laravel::now(),
    })
    .await?;

    Ok(redirect!(show, endpoint.id))
}

pub async fn show(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Page> {
    let endpoint = Endpoint::owned(&user, id).await?;
    let credential = match endpoint.credential_id {
        Some(id) => Credential::find(id).await?,
        None => None,
    };

    let since = metrics::hours_ago(24);
    let summary = metrics::summaries(user.id, since)
        .await?
        .into_iter()
        .find(|summary| summary.endpoint_id == endpoint.id as i64);
    let series = metrics::ttft_series(user.id, Some(endpoint.id), since, 1_200).await?;
    let samples = Sample::query()
        .filter(Sample::endpoint_id.eq(endpoint.id) & Sample::benchmark_id.is_null())
        .order_by(Sample::measured_at.desc())
        .limit(60)
        .get()
        .await?;
    let spent_today = spend::endpoint_today(&endpoint).await?;

    Ok(inertia::render(
        "endpoints/Show",
        props! { endpoint, credential, summary, series, samples, spentToday => spent_today },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    inertia: Inertia,
    Valid(form): Valid<EditEndpoint>,
) -> laravel::Result<HttpResponse> {
    let mut endpoint = Endpoint::owned(&user, id).await?;

    update!(endpoint {
        name: &form.name,
        input_price: form.input_price,
        output_price: form.output_price,
        probe_enabled: form.probe_enabled,
        probe_interval_seconds: form.probe_interval_seconds,
        probe_prompt: form.probe_prompt,
        probe_max_tokens: form.probe_max_tokens,
        probe_timeout_seconds: form.probe_timeout_seconds,
        daily_budget: form.daily_budget,
    })
    .await?;

    Ok(inertia.flash("toast", "Endpoint saved.").back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let endpoint = Endpoint::owned(&user, id).await?;
    let name = endpoint.name.clone();

    endpoint.delete().await?;
    inertia::flash("toast", format!("{name} and its history were deleted."))?;

    Ok(redirect!(index))
}

fn is_http_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}
