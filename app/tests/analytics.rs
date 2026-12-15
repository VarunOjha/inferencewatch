use app::models::{Endpoint, Provider, Sample, Setting, User};
use app::services::metrics;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn endpoint_for(user: &User, name: &str) -> laravel::Result<Endpoint> {
    create!(Endpoint {
        user_id: user.id,
        name,
        provider: Provider::OpenaiCompatible,
        base_url: "http://127.0.0.1:9/v1",
        model: "mock-model",
    })
    .await
}

async fn sample(endpoint: &Endpoint, ttft: f64, days_old: i64) -> laravel::Result<Sample> {
    create!(Sample {
        endpoint_id: endpoint.id,
        user_id: endpoint.user_id,
        outcome: Sample::OK,
        http_status: 200,
        ttft_ms: ttft,
        e2e_ms: ttft * 3.0,
        tokens_per_second: 50.0,
        cost: 0.001,
        measured_at: laravel::now() - days_old.days(),
    })
    .await
}

#[laravel::test]
async fn summaries_report_percentiles_availability_and_cost_per_endpoint(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let endpoint = endpoint_for(&user, "a").await?;

    for ttft in [100.0, 200.0, 300.0, 400.0, 500.0] {
        sample(&endpoint, ttft, 0).await?;
    }
    create!(Sample {
        endpoint_id: endpoint.id,
        user_id: user.id,
        outcome: "http_5xx",
        http_status: 503,
        measured_at: laravel::now(),
    })
    .await?;

    let summaries = metrics::summaries(user.id, metrics::hours_ago(24)).await?;
    let summary = &summaries[0];

    assert_eq!((summary.total, summary.ok), (6, 5));
    assert_eq!(summary.ttft_p50, Some(300.0));
    assert!((summary.cost - 0.005).abs() < 1e-9);

    Ok(())
}

#[laravel::test]
async fn compare_and_analytics_render_and_never_include_other_users_data(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let mine = endpoint_for(&user, "mine-one").await?;
    endpoint_for(&user, "mine-two").await?;
    let theirs = endpoint_for(&other, "someone-elses-endpoint").await?;
    sample(&mine, 250.0, 1).await?;
    sample(&theirs, 9_999.0, 1).await?;

    app.get("/compare?days=7")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Compare")
        .has("summaries");
    app.get("/compare")
        .acting_as(&user)
        .await
        .assert_dont_see("someone-elses-endpoint");

    app.get("/analytics?days=30")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_dont_see("someone-elses-endpoint");

    // Asking for another user's endpoint id falls back to the user's own data.
    app.get(format!("/analytics?days=30&endpoint={}", theirs.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_dont_see("9999");

    let series = metrics::e2e_series(user.id, Some(theirs.id), metrics::days_ago(30), 86_400).await?;
    assert!(series.is_empty(), "queries are scoped by user as well as endpoint");

    Ok(())
}

#[laravel::test]
async fn pruning_deletes_only_samples_older_than_the_retention(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let endpoint = endpoint_for(&user, "a").await?;
    let old = sample(&endpoint, 100.0, 40).await?;
    let recent = sample(&endpoint, 100.0, 5).await?;

    assert_eq!(metrics::prune(30).await?, 1);
    assert!(Sample::find(old.id).await?.is_none());
    assert!(Sample::find(recent.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn only_admins_change_retention(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    app.put("/settings/retention")
        .acting_as(&member)
        .form([("days", "14")])
        .await
        .assert_forbidden();
    assert_eq!(Setting::retention_days().await?, Setting::DEFAULT_RETENTION_DAYS);

    app.put("/settings/retention")
        .acting_as(&admin)
        .form([("days", "14")])
        .await
        .assert_valid(&[]);
    assert_eq!(Setting::retention_days().await?, 14);

    Ok(())
}

#[laravel::test]
async fn budgets_page_and_instance_pause_respect_roles(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    app.get("/settings/budget").acting_as(&member).await.assert_ok();
    app.put("/settings/budget")
        .acting_as(&member)
        .form([("monthly_budget", "25"), ("probes_paused", "true")])
        .await
        .assert_valid(&[]);

    let member = User::find_or_fail(member.id).await?;
    assert!(member.probes_paused);
    assert_eq!(member.monthly_budget.to_string(), "25.0000");

    app.put("/settings/instance-pause")
        .acting_as(&member)
        .form([("paused", "true")])
        .await
        .assert_forbidden();
    assert!(!Setting::probes_paused().await?);

    app.put("/settings/instance-pause")
        .acting_as(&admin)
        .form([("paused", "true")])
        .await;
    assert!(Setting::probes_paused().await?);

    Ok(())
}
