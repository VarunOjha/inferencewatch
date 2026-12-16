use std::time::Duration;

use app::actions::probes::{self, Blocked};
use app::jobs::RunProbe;
use app::models::{Endpoint, EndpointStatus, Provider, Sample, Setting, User};
use inferencewatch_engine::mock::{MockBehavior, MockServer};
use laravel::model::{create, update};
use laravel::queue;
use laravel::testing::prelude::*;

async fn endpoint_at(user: &User, base_url: String) -> laravel::Result<Endpoint> {
    create!(Endpoint {
        user_id: user.id,
        name: "mock",
        provider: Provider::OpenaiCompatible,
        base_url,
        model: "mock-model",
        probe_timeout_seconds: 5,
    })
    .await
}

fn streaming() -> MockBehavior {
    MockBehavior {
        first_token_delay: Duration::from_millis(40),
        inter_token_delay: Duration::from_millis(5),
        chunks: 8,
        usage: Some((12, 8)),
        ..MockBehavior::default()
    }
}

#[laravel::test]
async fn a_probe_stores_a_measured_sample_and_marks_the_endpoint_operational(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let server = MockServer::start(streaming()).await;
    let endpoint = endpoint_at(&user, server.base_url()).await?;

    app.job(RunProbe {
        endpoint_id: endpoint.id,
        manual: false,
    })
    .await
    .assert_succeeded();

    let sample = Sample::query()
        .filter(Sample::endpoint_id.eq(endpoint.id))
        .first_or_fail()
        .await?;
    assert!(sample.succeeded());
    assert!(
        sample.ttft_ms.is_some_and(|ttft| ttft >= 35.0),
        "ttft was {:?}",
        sample.ttft_ms
    );
    assert!(sample.e2e_ms > sample.ttft_ms);
    assert_eq!(sample.completion_tokens, Some(8));
    assert!(sample.tokens_reported);

    let endpoint = Endpoint::find_or_fail(endpoint.id).await?;
    assert_eq!(endpoint.status, EndpointStatus::Operational);
    assert!(endpoint.last_probed_at.is_some());
    assert_eq!(server.request_count(), 1);

    Ok(())
}

#[laravel::test]
async fn repeated_failures_take_an_endpoint_from_degraded_to_down(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let server = MockServer::start(MockBehavior::error(503)).await;
    let endpoint = endpoint_at(&user, server.base_url()).await?;

    app.job(RunProbe {
        endpoint_id: endpoint.id,
        manual: false,
    })
    .await
    .assert_succeeded();
    assert_eq!(
        Endpoint::find_or_fail(endpoint.id).await?.status,
        EndpointStatus::Degraded
    );

    for _ in 0..2 {
        app.job(RunProbe {
            endpoint_id: endpoint.id,
            manual: false,
        })
        .await
        .assert_succeeded();
    }

    let endpoint = Endpoint::find_or_fail(endpoint.id).await?;
    assert_eq!(endpoint.status, EndpointStatus::Down);
    assert_eq!(endpoint.consecutive_failures, 3);
    assert_eq!(Sample::query().filter(Sample::outcome.eq("http_5xx")).count().await?, 3);

    Ok(())
}

#[laravel::test]
async fn a_429_marks_the_endpoint_rate_limited(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let server = MockServer::start(MockBehavior::error(429)).await;
    let endpoint = endpoint_at(&user, server.base_url()).await?;

    app.job(RunProbe {
        endpoint_id: endpoint.id,
        manual: false,
    })
    .await
    .assert_succeeded();

    assert_eq!(
        Endpoint::find_or_fail(endpoint.id).await?.status,
        EndpointStatus::RateLimited
    );

    Ok(())
}

#[laravel::test]
async fn pause_switches_stop_requests_before_they_are_sent(_app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let server = MockServer::start(streaming()).await;
    let mut endpoint = endpoint_at(&user, server.base_url()).await?;

    assert!(probes::run(&mut endpoint).await?.is_ok());

    update!(user { probes_paused: true }).await?;
    assert_eq!(probes::run(&mut endpoint).await?.unwrap_err(), Blocked::UserPaused);

    update!(user { probes_paused: false }).await?;
    Setting::pause_probes(true).await?;
    assert_eq!(probes::run(&mut endpoint).await?.unwrap_err(), Blocked::InstancePaused);

    assert_eq!(
        server.request_count(),
        1,
        "blocked probes must never reach the endpoint"
    );

    Ok(())
}

#[laravel::test]
async fn due_endpoints_are_queued_once_and_paused_ones_are_skipped(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let due = endpoint_at(&user, "http://127.0.0.1:9/v1".into()).await?;
    let mut paused = endpoint_at(&user, "http://127.0.0.1:9/v1".into()).await?;
    update!(paused { probe_enabled: false }).await?;
    let queue = queue::fake();

    assert_eq!(probes::dispatch_due().await?, 1);
    assert_eq!(
        probes::dispatch_due().await?,
        0,
        "the next slot is claimed when a probe is queued"
    );

    queue.assert_pushed_where::<RunProbe>(|job| job.endpoint_id == due.id);

    Ok(())
}

#[laravel::test]
async fn a_reasoning_model_that_spends_its_tokens_thinking_still_gets_ttft_and_throughput(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let thinking_only = MockBehavior {
        first_token_delay: Duration::from_millis(40),
        inter_token_delay: Duration::from_millis(5),
        reasoning_chunks: 8,
        chunks: 0,
        usage: Some((12, 8)),
        ..MockBehavior::default()
    };
    let server = MockServer::start(thinking_only).await;
    let endpoint = endpoint_at(&user, server.base_url()).await?;

    app.job(RunProbe {
        endpoint_id: endpoint.id,
        manual: false,
    })
    .await
    .assert_succeeded();

    let sample = Sample::query()
        .filter(Sample::endpoint_id.eq(endpoint.id))
        .first_or_fail()
        .await?;
    assert!(sample.succeeded());
    assert!(
        sample.ttft_ms.is_some_and(|ttft| ttft >= 35.0),
        "ttft was {:?}",
        sample.ttft_ms
    );
    assert!(sample.ttfa_ms.is_none(), "no answer text arrived");
    assert!(sample.tpot_ms.is_some() && sample.tokens_per_second.is_some());

    Ok(())
}

#[laravel::test]
async fn thinking_then_answering_records_both_times(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let reasoning = MockBehavior {
        first_token_delay: Duration::from_millis(30),
        inter_token_delay: Duration::from_millis(20),
        reasoning_chunks: 4,
        reasoning_field: "reasoning_content".into(),
        chunks: 3,
        usage: Some((12, 7)),
        ..MockBehavior::default()
    };
    let server = MockServer::start(reasoning).await;
    let endpoint = endpoint_at(&user, server.base_url()).await?;

    app.job(RunProbe {
        endpoint_id: endpoint.id,
        manual: false,
    })
    .await
    .assert_succeeded();

    let sample = Sample::query()
        .filter(Sample::endpoint_id.eq(endpoint.id))
        .first_or_fail()
        .await?;
    let (ttft, ttfa) = (sample.ttft_ms.expect("ttft"), sample.ttfa_ms.expect("ttfa"));
    assert!(ttfa >= ttft + 60.0, "answer at {ttfa} ms, first token at {ttft} ms");

    Ok(())
}
