use app::models::{Credential, Endpoint, Provider, User};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn credential_for(user: &User) -> laravel::Result<Credential> {
    create!(Credential {
        user_id: user.id,
        provider: Provider::Openrouter,
        label: "Test key",
        secret: "sk-or-v1-test-secret-1234",
        last_four: "1234",
    })
    .await
}

fn fake_openrouter() -> client::HttpFake {
    client::fake().with("openrouter.ai/api/v1/key", json!({ "data": { "label": "test" } }))
}

fn endpoint_form(credential: &Credential) -> Vec<(&'static str, String)> {
    vec![
        ("name", "gpt-4o-mini".into()),
        ("provider", "openrouter".into()),
        ("credential_id", credential.id.to_string()),
        ("model", "openai/gpt-4o-mini".into()),
        ("probe_interval_seconds", "300".into()),
        ("probe_prompt", "short".into()),
        ("probe_max_tokens", "32".into()),
        ("daily_budget", "0.25".into()),
        ("input_price", "0.15".into()),
        ("output_price", "0.6".into()),
    ]
}

#[laravel::test]
async fn a_valid_openrouter_key_is_saved_encrypted_and_never_serialized(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let http = fake_openrouter();

    app.post("/settings/credentials")
        .acting_as(&user)
        .form([
            ("provider", "openrouter"),
            ("label", "Personal"),
            ("secret", "sk-or-v1-abcdefgh9876"),
        ])
        .await
        .assert_valid(&[]);

    http.assert_sent_count(1);

    let credential = Credential::query()
        .filter(Credential::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    assert_eq!(credential.last_four, "9876");
    assert_eq!(credential.secret.as_str(), "sk-or-v1-abcdefgh9876");

    app.assert_database_missing("credentials", json!({ "secret": "sk-or-v1-abcdefgh9876" }))
        .await;

    app.get("/settings/credentials")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_dont_see("sk-or-v1-abcdefgh9876")
        .assert_see("9876");

    Ok(())
}

#[laravel::test]
async fn a_key_openrouter_rejects_is_not_saved(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let _http = client::fake().with("openrouter.ai/api/v1/key", 401);

    app.post("/settings/credentials")
        .acting_as(&user)
        .form([
            ("provider", "openrouter"),
            ("label", "Bad"),
            ("secret", "sk-or-v1-not-a-real-key"),
        ])
        .await
        .assert_invalid(&["secret"]);

    assert_eq!(Credential::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn an_endpoint_is_created_from_what_the_user_typed_without_calling_openrouter(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let credential = credential_for(&user).await?;
    let http = client::fake();

    app.post("/endpoints")
        .acting_as(&user)
        .form(endpoint_form(&credential))
        .await
        .assert_valid(&[]);

    http.assert_nothing_sent();

    let endpoint = Endpoint::query()
        .filter(Endpoint::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    assert_eq!(endpoint.base_url, "https://openrouter.ai/api/v1");
    assert_eq!(endpoint.model, "openai/gpt-4o-mini");
    assert_eq!(
        endpoint.input_price.map(|price| price.to_string()).as_deref(),
        Some("0.1500000000")
    );
    assert_eq!(
        endpoint.output_price.map(|price| price.to_string()).as_deref(),
        Some("0.6000000000")
    );
    assert_eq!(endpoint.probe_timeout_seconds, 30);
    assert!(endpoint.probe_enabled);

    app.get("/endpoints/create").acting_as(&user).await.assert_ok();
    http.assert_nothing_sent();

    app.get("/endpoints")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("endpoints/Index");
    app.get(format!("/endpoints/{}", endpoint.id))
        .acting_as(&user)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn an_openrouter_endpoint_must_have_prices_so_budgets_can_work(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let credential = credential_for(&user).await?;

    let mut form = endpoint_form(&credential);
    form.retain(|(name, _)| !name.ends_with("_price"));

    app.post("/endpoints")
        .acting_as(&user)
        .form(form)
        .await
        .assert_invalid(&["input_price"]);
    assert_eq!(Endpoint::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn an_openrouter_endpoint_needs_an_openrouter_credential(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let credential = credential_for(&user).await?;
    let _http = fake_openrouter();

    let mut form = endpoint_form(&credential);
    form.retain(|(name, _)| *name != "credential_id");

    app.post("/endpoints")
        .acting_as(&user)
        .form(form)
        .await
        .assert_invalid(&["credential_id"]);

    Ok(())
}

#[laravel::test]
async fn a_local_endpoint_needs_a_base_url_but_no_key(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let form = |base_url: &'static str| {
        [
            ("name", "local llama"),
            ("provider", "openai_compatible"),
            ("base_url", base_url),
            ("model", "llama3.2"),
            ("probe_interval_seconds", "60"),
            ("probe_prompt", "short"),
            ("probe_max_tokens", "32"),
            ("daily_budget", "0"),
        ]
    };

    app.post("/endpoints")
        .acting_as(&user)
        .form(form("ftp://nope"))
        .await
        .assert_invalid(&["base_url"]);
    app.post("/endpoints")
        .acting_as(&user)
        .form(form("http://ollama:11434/v1/"))
        .await
        .assert_valid(&[]);

    let endpoint = Endpoint::query()
        .filter(Endpoint::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    assert_eq!(endpoint.base_url, "http://ollama:11434/v1");
    assert_eq!(endpoint.credential_id, None);

    Ok(())
}

#[laravel::test]
async fn users_cannot_see_or_change_each_others_endpoints_or_credentials(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let credential = credential_for(&owner).await?;
    let _http = fake_openrouter();

    app.post("/endpoints")
        .acting_as(&owner)
        .form(endpoint_form(&credential))
        .await;
    let endpoint = Endpoint::query()
        .filter(Endpoint::user_id.eq(owner.id))
        .first_or_fail()
        .await?;
    let url = format!("/endpoints/{}", endpoint.id);

    app.get(&url).acting_as(&other).await.assert_not_found();
    app.delete(&url).acting_as(&other).await.assert_not_found();
    app.delete(format!("/settings/credentials/{}", credential.id))
        .acting_as(&other)
        .await
        .assert_not_found();
    app.post("/endpoints")
        .acting_as(&other)
        .form(endpoint_form(&credential))
        .await
        .assert_not_found();

    app.assert_model_exists(&endpoint).await;
    app.assert_model_exists(&credential).await;

    Ok(())
}

#[laravel::test]
async fn a_credential_in_use_cannot_be_removed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let credential = credential_for(&user).await?;
    let _http = fake_openrouter();

    app.post("/endpoints")
        .acting_as(&user)
        .form(endpoint_form(&credential))
        .await;

    app.delete(format!("/settings/credentials/{}", credential.id))
        .acting_as(&user)
        .await
        .assert_unprocessable();
    app.assert_model_exists(&credential).await;

    Ok(())
}

#[laravel::test]
async fn the_owner_can_edit_pause_and_delete_an_endpoint(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let credential = credential_for(&user).await?;
    let _http = fake_openrouter();

    app.post("/endpoints")
        .acting_as(&user)
        .form(endpoint_form(&credential))
        .await;
    let endpoint = Endpoint::query()
        .filter(Endpoint::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    let url = format!("/endpoints/{}", endpoint.id);

    app.patch(&url)
        .acting_as(&user)
        .form([
            ("name", "renamed"),
            ("probe_interval_seconds", "900"),
            ("probe_prompt", "medium"),
            ("probe_max_tokens", "64"),
            ("probe_timeout_seconds", "20"),
            ("daily_budget", "1.50"),
            ("input_price", "0.2"),
            ("output_price", "0.8"),
        ])
        .await
        .assert_valid(&[]);

    let edited = Endpoint::find_or_fail(endpoint.id).await?;
    assert_eq!(edited.name, "renamed");
    assert!(!edited.probe_enabled);
    assert_eq!(edited.probe_interval_seconds, 900);
    assert_eq!(
        edited.output_price.map(|price| price.to_string()).as_deref(),
        Some("0.8000000000")
    );

    app.delete(&url).acting_as(&user).await.assert_redirect_to("/endpoints");
    app.assert_model_missing(&endpoint).await;

    Ok(())
}
