use app::jobs::{DeliverWebhook, RunProbe};
use app::models::{Endpoint, Incident, IncidentKind, Provider, User};
use inferencewatch_engine::mock::{MockBehavior, MockServer};
use laravel::http::client;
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

#[laravel::test]
async fn an_outage_opens_one_incident_and_recovery_resolves_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let server = MockServer::start_with(|index| {
        if index < 4 {
            MockBehavior::error(503)
        } else {
            MockBehavior::default()
        }
    })
    .await;
    let endpoint = endpoint_at(&user, server.base_url()).await?;
    let probe = || RunProbe {
        endpoint_id: endpoint.id,
        manual: false,
    };

    for _ in 0..4 {
        app.job(probe()).await.assert_succeeded();
    }

    let open = Incident::query()
        .filter(Incident::endpoint_id.eq(endpoint.id))
        .get()
        .await?;
    assert_eq!(open.len(), 1, "one incident, not one per failed probe");
    assert_eq!(open[0].kind, IncidentKind::Down);
    assert!(open[0].resolved_at.is_none());

    app.job(probe()).await.assert_succeeded();

    assert!(Incident::find_or_fail(open[0].id).await?.resolved_at.is_some());

    Ok(())
}

#[laravel::test]
async fn repeated_429s_open_a_rate_limit_incident(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let server = MockServer::start(MockBehavior::error(429)).await;
    let endpoint = endpoint_at(&user, server.base_url()).await?;

    for _ in 0..3 {
        app.job(RunProbe {
            endpoint_id: endpoint.id,
            manual: false,
        })
        .await
        .assert_succeeded();
    }

    assert!(
        Incident::open_for(endpoint.id, IncidentKind::RateLimited)
            .await?
            .is_some()
    );

    Ok(())
}

#[laravel::test]
async fn opening_an_incident_queues_a_webhook_which_posts_to_the_users_url(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    update!(user {
        webhook_url: "https://hooks.example.test/iw".to_owned()
    })
    .await?;
    let server = MockServer::start(MockBehavior::error(503)).await;
    let endpoint = endpoint_at(&user, server.base_url()).await?;

    {
        let queue = queue::fake();

        for _ in 0..3 {
            app::actions::probes::run(&mut Endpoint::find_or_fail(endpoint.id).await?)
                .await?
                .ok();
        }

        queue.assert_pushed_where::<DeliverWebhook>(|job| job.event == "incident.opened");
    }

    let incident = Incident::open_for(endpoint.id, IncidentKind::Down)
        .await?
        .expect("an open incident");
    let http = client::fake().with("hooks.example.test/*", 200);

    app.job(DeliverWebhook {
        incident_id: incident.id,
        event: "incident.opened".into(),
    })
    .await
    .assert_succeeded();

    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn the_alerts_page_lists_only_the_users_own_incidents(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    let theirs = endpoint_at(&other, "http://127.0.0.1:9/v1".into()).await?;

    create!(Incident {
        user_id: other.id,
        endpoint_id: theirs.id,
        kind: IncidentKind::Down,
        title: "someone else's outage",
        detail: "private",
        opened_at: laravel::now(),
    })
    .await?;

    app.get("/settings/alerts")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_dont_see("someone else's outage");
    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_dont_see("someone else's outage");

    Ok(())
}

#[laravel::test]
async fn a_webhook_url_must_be_http(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/alerts")
        .acting_as(&user)
        .form([("webhook_url", "ftp://nope")])
        .await
        .assert_invalid(&["webhook_url"]);
    app.put("/settings/alerts")
        .acting_as(&user)
        .form([("webhook_url", "https://hooks.example.test/iw")])
        .await
        .assert_valid(&[]);

    assert_eq!(
        User::find_or_fail(user.id).await?.webhook_url.as_deref(),
        Some("https://hooks.example.test/iw")
    );

    Ok(())
}
