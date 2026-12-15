use app::models::{Role, User};
use laravel::Application;
use laravel::testing::prelude::*;

fn with_admin_env() -> Application {
    app::testing::configure()
        .with_env("IW_ADMIN_EMAIL", "Boss@Example.com")
        .with_env("IW_ADMIN_PASSWORD", "a long enough password")
        .create()
}

fn with_short_password() -> Application {
    app::testing::configure()
        .with_env("IW_ADMIN_EMAIL", "boss@example.com")
        .with_env("IW_ADMIN_PASSWORD", "short")
        .create()
}

#[laravel::test(app = with_admin_env)]
async fn the_first_admin_is_created_from_the_environment(app: Application) -> laravel::Result<()> {
    app.command("admin:ensure").await.assert_successful();

    let admin = User::query()
        .filter(User::email.eq("boss@example.com"))
        .first_or_fail()
        .await?;
    assert_eq!(admin.role, Role::Admin);

    app.post("/login")
        .form([("email", "boss@example.com"), ("password", "a long enough password")])
        .await
        .assert_authenticated_as(&admin);

    Ok(())
}

#[laravel::test(app = with_admin_env)]
async fn the_environment_is_ignored_once_an_admin_exists(app: Application) -> laravel::Result<()> {
    User::factory().admin().create().await?;

    app.command("admin:ensure").await.assert_successful();

    assert!(
        !User::query()
            .filter(User::email.eq("boss@example.com"))
            .exists()
            .await?
    );

    Ok(())
}

#[laravel::test(app = with_short_password)]
async fn a_short_admin_password_is_refused(app: Application) -> laravel::Result<()> {
    app.command("admin:ensure").await.assert_failed();

    assert_eq!(User::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn admin_ensure_fails_without_credentials(app: Application) {
    app.command("admin:ensure").await.assert_failed();
}
