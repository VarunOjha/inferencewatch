use std::time::Duration;

use inferencewatch_engine::{
    ApiKey, ChatRequest, Endpoint as Target, FailureClass, OpenAiCompatible, Outcome, Provider as _, RequestResult,
};
use laravel::model::{create, update};
use laravel::time::ToSpan;

use crate::actions::incidents;
use crate::jobs::RunProbe;
use crate::models::{Credential, Endpoint, EndpointStatus, Sample, Setting, User};

const FAILURES_BEFORE_DOWN: i32 = 3;

/// Why a probe was not sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocked {
    InstancePaused,
    UserPaused,
    OwnerInactive,
}

impl Blocked {
    pub fn message(self) -> &'static str {
        match self {
            Self::InstancePaused => "An admin has paused all probes on this instance.",
            Self::UserPaused => "Your probes are paused. Resume them under Settings.",
            Self::OwnerInactive => "The account that owns this endpoint is not active.",
        }
    }
}

/// Queue a probe for every endpoint that is due. Returns how many were queued.
pub async fn dispatch_due() -> laravel::Result<u64> {
    let now = laravel::now().timestamp();
    let due = Endpoint::query()
        .filter(
            Endpoint::probe_enabled.eq(true) & (Endpoint::next_probe_at.is_null() | Endpoint::next_probe_at.le(now)),
        )
        .get()
        .await?;

    let mut queued = 0;

    for mut endpoint in due {
        // Claim the slot first so a slow worker never causes the same probe to be queued twice...
        let next = laravel::now() + i64::from(endpoint.probe_interval_seconds).seconds();
        update!(endpoint { next_probe_at: next }).await?;

        RunProbe {
            endpoint_id: endpoint.id,
            manual: false,
        }
        .dispatch()
        .await?;
        queued += 1;
    }

    Ok(queued)
}

/// Send one probe unless a pause switch blocks it, and record the result.
pub async fn run(endpoint: &mut Endpoint) -> laravel::Result<Result<Sample, Blocked>> {
    let owner = User::find_or_fail(endpoint.user_id).await?;

    if let Some(blocked) = blocked(&owner).await? {
        return Ok(Err(blocked));
    }

    let result = send(endpoint).await?;
    let sample = record(endpoint, &result, None, None).await?;

    let failures = if sample.succeeded() {
        0
    } else {
        endpoint.consecutive_failures + 1
    };
    let status = match &result.outcome {
        Outcome::Success => EndpointStatus::Operational,
        Outcome::Failure {
            class: FailureClass::RateLimited,
            ..
        } => EndpointStatus::RateLimited,
        Outcome::Failure { .. } if failures >= FAILURES_BEFORE_DOWN => EndpointStatus::Down,
        Outcome::Failure { .. } => EndpointStatus::Degraded,
    };

    update!(endpoint {
        status,
        consecutive_failures: failures,
        last_probed_at: sample.measured_at
    })
    .await?;
    incidents::evaluate(endpoint, &sample).await?;

    Ok(Ok(sample))
}

/// The pause switches: the admin's for the whole instance, and the owner's own.
pub async fn blocked(owner: &User) -> laravel::Result<Option<Blocked>> {
    if Setting::probes_paused().await? {
        return Ok(Some(Blocked::InstancePaused));
    }

    if !owner.is_active() {
        return Ok(Some(Blocked::OwnerInactive));
    }

    if owner.probes_paused {
        return Ok(Some(Blocked::UserPaused));
    }

    Ok(None)
}

/// The engine client for an endpoint, with its key decrypted. Only the worker should call this.
pub async fn client(endpoint: &Endpoint) -> laravel::Result<OpenAiCompatible> {
    let mut target = Target::new(endpoint.base_url.clone());

    if let Some(id) = endpoint.credential_id
        && let Some(mut credential) = Credential::find(id).await?
    {
        target = target.with_api_key(ApiKey::new(credential.secret.as_str()));
        update!(credential {
            last_used_at: laravel::now()
        })
        .await?;
    }

    OpenAiCompatible::new(target).map_err(|error| laravel::Error::msg(error.to_string()))
}

pub fn probe_request(endpoint: &Endpoint) -> ChatRequest {
    ChatRequest::prompt(endpoint.model.clone(), endpoint.probe_prompt.text())
        .with_max_tokens(endpoint.probe_max_tokens.max(1) as u32)
        .with_temperature(0.0)
        .with_timeout(Duration::from_secs(endpoint.probe_timeout_seconds.max(1) as u64))
}

/// Store one engine result as a sample.
pub async fn record(
    endpoint: &Endpoint,
    result: &RequestResult,
    benchmark_id: Option<i64>,
    stage: Option<i32>,
) -> laravel::Result<Sample> {
    let metrics = &result.metrics;
    let (outcome, error) = match &result.outcome {
        Outcome::Success => (Sample::OK.to_owned(), None),
        Outcome::Failure { class, message, .. } => (
            class.as_str().to_owned(),
            Some(message.chars().take(500).collect::<String>()),
        ),
    };
    let tokens = |value: u64| i32::try_from(value).unwrap_or(i32::MAX);

    create!(Sample {
        endpoint_id: endpoint.id,
        user_id: endpoint.user_id,
        benchmark_id,
        stage,
        outcome,
        http_status: result.http_status.map(i32::from),
        ttft_ms: metrics.ttft_ms.as_ref().map(|metric| metric.value),
        ttfa_ms: metrics.ttfa_ms.as_ref().map(|metric| metric.value),
        e2e_ms: metrics.e2e_ms.as_ref().map(|metric| metric.value),
        tpot_ms: metrics.tpot_ms.as_ref().map(|metric| metric.value),
        tokens_per_second: metrics.tokens_per_second.as_ref().map(|metric| metric.value),
        itl_p50_ms: metrics.inter_token.as_ref().map(|stats| stats.p50_ms),
        itl_p95_ms: metrics.inter_token.as_ref().map(|stats| stats.p95_ms),
        itl_max_ms: metrics.inter_token.as_ref().map(|stats| stats.max_ms),
        prompt_tokens: metrics.prompt_tokens.as_ref().map(|metric| tokens(metric.value)),
        completion_tokens: metrics.output_tokens.as_ref().map(|metric| tokens(metric.value)),
        tokens_reported: result.usage.is_some(),
        upstream: result.upstream_provider.clone(),
        error,
        measured_at: laravel::now(),
    })
    .await
}

async fn send(endpoint: &Endpoint) -> laravel::Result<RequestResult> {
    let client = client(endpoint).await?;

    Ok(client.chat(&probe_request(endpoint)).await)
}
