use std::time::Duration;

use app::jobs::RunBenchmark;
use app::models::{Benchmark, BenchmarkStatus, Endpoint, Provider, Sample, User};
use inferencewatch_engine::mock::{MockBehavior, MockServer};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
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

fn form(endpoint: &Endpoint, concurrency: &str, max_cost: &str) -> Vec<(&'static str, String)> {
    vec![
        ("endpoint_id", endpoint.id.to_string()),
        ("concurrency", concurrency.into()),
        ("requests_per_stage", "6".into()),
        ("prompt", "short".into()),
        ("max_tokens", "16".into()),
        ("max_cost", max_cost.into()),
        ("confirmed", "true".into()),
    ]
}

async fn latest(user: &User) -> laravel::Result<Benchmark> {
    Benchmark::query()
        .filter(Benchmark::user_id.eq(user.id))
        .order_by(Benchmark::id.desc())
        .first_or_fail()
        .await
}

#[laravel::test]
async fn a_confirmed_benchmark_runs_every_stage_and_stores_each_request(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let server = MockServer::start(MockBehavior {
        chunks: 6,
        usage: Some((10, 6)),
        ..MockBehavior::default()
    })
    .await;
    let endpoint = endpoint_at(&user, server.base_url()).await?;

    app.post("/benchmarks")
        .acting_as(&user)
        .form(form(&endpoint, "1, 3", "1"))
        .await
        .assert_valid(&[]);

    let benchmark = latest(&user).await?;
    assert_eq!(benchmark.status, BenchmarkStatus::Completed, "{:?}", benchmark.error);
    assert_eq!(benchmark.requests_total, 12);
    assert_eq!(benchmark.requests_done, 12);
    assert_eq!(benchmark.errors, 0);
    assert_eq!(benchmark.stages.as_array().map(Vec::len), Some(2));
    assert_eq!(
        Sample::query()
            .filter(Sample::benchmark_id.eq(benchmark.id as i64))
            .count()
            .await?,
        12
    );
    assert_eq!(server.request_count(), 12);

    app.get(format!("/benchmarks/{}", benchmark.id))
        .acting_as(&user)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn benchmark_samples_do_not_count_as_probes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let server = MockServer::start(MockBehavior::default()).await;
    let endpoint = endpoint_at(&user, server.base_url()).await?;

    app.post("/benchmarks")
        .acting_as(&user)
        .form(form(&endpoint, "2", "1"))
        .await;

    let summaries = app::services::metrics::summaries(user.id, app::services::metrics::hours_ago(1)).await?;
    assert!(summaries.is_empty(), "dashboards aggregate probes only");

    Ok(())
}

#[laravel::test]
async fn nothing_is_sent_without_confirmation_or_with_bad_levels(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let server = MockServer::start(MockBehavior::default()).await;
    let endpoint = endpoint_at(&user, server.base_url()).await?;

    let mut unconfirmed = form(&endpoint, "1", "1");
    unconfirmed.retain(|(name, _)| *name != "confirmed");
    app.post("/benchmarks")
        .acting_as(&user)
        .form(unconfirmed)
        .await
        .assert_invalid(&["confirmed"]);

    for levels in ["0", "1, 999", "a, b", "1,2,3,4,5,6,7"] {
        app.post("/benchmarks")
            .acting_as(&user)
            .form(form(&endpoint, levels, "1"))
            .await
            .assert_invalid(&["concurrency"]);
    }

    assert_eq!(server.request_count(), 0);
    assert_eq!(Benchmark::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn a_run_whose_forecast_exceeds_the_hard_stop_or_budget_is_refused(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let server = MockServer::start(MockBehavior::default()).await;
    let mut endpoint = endpoint_at(&user, server.base_url()).await?;
    let price: Decimal = "1000".parse().expect("a decimal");
    update!(endpoint {
        input_price: price.clone(),
        output_price: price
    })
    .await?;

    app.post("/benchmarks")
        .acting_as(&user)
        .form(form(&endpoint, "1", "0.0001"))
        .await
        .assert_invalid(&["max_cost"]);

    let tiny: Decimal = "0.0001".parse().expect("a decimal");
    update!(user { monthly_budget: tiny }).await?;
    app.post("/benchmarks")
        .acting_as(&user)
        .form(form(&endpoint, "1", "100"))
        .await
        .assert_invalid(&["max_cost"]);

    assert_eq!(server.request_count(), 0);
    assert_eq!(Benchmark::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_spend_cap_stops_a_run_early(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let server = MockServer::start(MockBehavior {
        chunks: 16,
        usage: Some((24, 16)),
        ..MockBehavior::default()
    })
    .await;
    let mut endpoint = endpoint_at(&user, server.base_url()).await?;
    let price: Decimal = "10".parse().expect("a decimal");
    update!(endpoint {
        input_price: price.clone(),
        output_price: price
    })
    .await?;

    // 40 tokens at $10 per million is $0.0004 a request; a $0.001 stop allows only a couple.
    let mut benchmark = create!(Benchmark {
        user_id: user.id,
        endpoint_id: endpoint.id,
        concurrency: "1",
        requests_per_stage: 20,
        max_tokens: 16,
        max_cost: 0.001,
        requests_total: 20,
        stages: serde_json::json!([]),
    })
    .await?;

    app.job(RunBenchmark {
        benchmark_id: benchmark.id,
    })
    .await
    .assert_succeeded();

    benchmark = Benchmark::find_or_fail(benchmark.id).await?;
    assert_eq!(benchmark.status, BenchmarkStatus::SpendCap);
    assert!(benchmark.requests_done < 20, "sent {}", benchmark.requests_done);
    assert!(benchmark.cost <= 0.001 + 1e-9, "spent {}", benchmark.cost);

    Ok(())
}

#[laravel::test]
async fn a_running_benchmark_can_be_aborted(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let slow = MockBehavior {
        first_token_delay: Duration::from_millis(400),
        ..MockBehavior::default()
    };
    let server = MockServer::start(slow).await;
    let endpoint = endpoint_at(&user, server.base_url()).await?;

    let benchmark = create!(Benchmark {
        user_id: user.id,
        endpoint_id: endpoint.id,
        concurrency: "1",
        requests_per_stage: 200,
        max_tokens: 16,
        max_cost: 1.0,
        requests_total: 200,
        abort_requested: true,
        status: BenchmarkStatus::Running,
        stages: serde_json::json!([]),
    })
    .await?;

    let mut running = Benchmark::find_or_fail(benchmark.id).await?;
    app::actions::benchmarks::run(&mut running).await?;

    let finished = Benchmark::find_or_fail(benchmark.id).await?;
    assert_eq!(finished.status, BenchmarkStatus::Aborted);
    assert!(
        finished.requests_done < 20,
        "an aborted run stops quickly, sent {}",
        finished.requests_done
    );

    Ok(())
}

#[laravel::test]
async fn abort_baseline_and_export_are_limited_to_the_owner(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let server = MockServer::start(MockBehavior::default()).await;
    let endpoint = endpoint_at(&owner, server.base_url()).await?;

    app.post("/benchmarks")
        .acting_as(&owner)
        .form(form(&endpoint, "1", "1"))
        .await;
    let benchmark = latest(&owner).await?;
    let base = format!("/benchmarks/{}", benchmark.id);

    app.get(&base).acting_as(&other).await.assert_not_found();
    app.get(format!("{base}/export"))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.post(format!("{base}/abort"))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.post(format!("{base}/baseline"))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.post("/benchmarks")
        .acting_as(&other)
        .form(form(&endpoint, "1", "1"))
        .await
        .assert_not_found();

    app.post(format!("{base}/baseline")).acting_as(&owner).await;
    assert!(Benchmark::find_or_fail(benchmark.id).await?.is_baseline);

    app.get(format!("{base}/export"))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/csv")
        .assert_see("stage,outcome,http_status");
    app.get(format!("{base}/export?format=json"))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json_count_at("requests", 6);

    Ok(())
}

#[laravel::test]
async fn only_one_benchmark_runs_per_user_at_a_time(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let endpoint = endpoint_at(&user, "http://127.0.0.1:9/v1".into()).await?;
    let queue = queue::fake();

    app.post("/benchmarks")
        .acting_as(&user)
        .form(form(&endpoint, "1", "1"))
        .await
        .assert_valid(&[]);
    app.post("/benchmarks")
        .acting_as(&user)
        .form(form(&endpoint, "1", "1"))
        .await
        .assert_invalid(&["endpoint_id"]);

    queue.assert_pushed_times::<RunBenchmark>(1);

    Ok(())
}
