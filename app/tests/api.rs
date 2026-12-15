use app::models::{ApiToken, Endpoint, Provider, Sample, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn token_for(user: &User, plain: &str) -> laravel::Result<ApiToken> {
    create!(ApiToken {
        user_id: user.id,
        name: "test",
        token_hash: ApiToken::hash(plain),
        last_four: "test",
    })
    .await
}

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

#[laravel::test]
async fn the_version_is_public_and_everything_else_needs_a_token(app: Application) {
    app.get("/api/v1/version")
        .await
        .assert_ok()
        .assert_json_path("api", "v1");

    for path in [
        "/api/v1/endpoints",
        "/api/v1/benchmarks",
        "/api/v1/incidents",
        "/api/v1/endpoints/1/samples",
    ] {
        app.get(path).await.assert_unauthorized();
        app.get(path).token("iw_not-a-real-token").await.assert_unauthorized();
    }
}

#[laravel::test]
async fn a_token_reads_only_its_owners_data(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;
    token_for(&user, "iw_users-token").await?;
    let mine = endpoint_for(&user, "mine").await?;
    let theirs = endpoint_for(&other, "theirs").await?;
    create!(Sample {
        endpoint_id: mine.id,
        user_id: user.id,
        outcome: Sample::OK,
        ttft_ms: 250.0,
        measured_at: laravel::now(),
    })
    .await?;

    app.get("/api/v1/endpoints")
        .token("iw_users-token")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.name", "mine");

    app.get(format!("/api/v1/endpoints/{}/samples", mine.id))
        .token("iw_users-token")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1);
    app.get(format!("/api/v1/endpoints/{}/summary?hours=1", mine.id))
        .token("iw_users-token")
        .await
        .assert_ok()
        .assert_json_path("data.ttftP50", 250.0);

    for path in ["", "/summary", "/samples"] {
        app.get(format!("/api/v1/endpoints/{}{path}", theirs.id))
            .token("iw_users-token")
            .await
            .assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn responses_never_contain_secrets(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    token_for(&user, "iw_users-token").await?;
    endpoint_for(&user, "mine").await?;

    let body = app
        .get("/api/v1/endpoints")
        .token("iw_users-token")
        .await
        .assert_ok()
        .text();

    for forbidden in ["secret", "token_hash", "password", "webhook_url"] {
        assert!(!body.contains(forbidden), "the API leaked `{forbidden}`");
    }

    Ok(())
}

#[laravel::test]
async fn a_disabled_users_token_stops_working(app: Application) -> laravel::Result<()> {
    let user = User::factory().disabled().create().await?;
    token_for(&user, "iw_users-token").await?;

    app.get("/api/v1/endpoints")
        .token("iw_users-token")
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn tokens_are_created_shown_once_and_revoked_by_their_owner_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.post("/settings/api-tokens")
        .acting_as(&user)
        .form([("name", "Grafana")])
        .await
        .assert_valid(&[]);

    let token = ApiToken::query()
        .filter(ApiToken::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    assert_eq!(token.token_hash.len(), 64, "only a SHA-256 hash is stored");

    app.get("/settings/api-tokens")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_dont_see(&token.token_hash);

    app.delete(format!("/settings/api-tokens/{}", token.id))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.assert_model_exists(&token).await;

    app.delete(format!("/settings/api-tokens/{}", token.id))
        .acting_as(&user)
        .await;
    app.assert_model_missing(&token).await;

    Ok(())
}
