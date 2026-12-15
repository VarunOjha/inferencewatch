use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
    app.get("/settings/users").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");
}

#[laravel::test]
async fn users_can_sign_in_and_out(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "correct horse battery" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "correct horse battery")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "not the password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn disabled_and_pending_users_cannot_sign_in(app: Application) -> laravel::Result<()> {
    let disabled = User::factory().disabled().create().await?;
    let pending = User::factory().pending().create().await?;

    for user in [&disabled, &pending] {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "password")])
            .await
            .assert_invalid(&["email"])
            .assert_guest();
    }

    Ok(())
}

#[laravel::test]
async fn a_user_disabled_while_signed_in_is_signed_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().disabled().create().await?;

    app.get("/").acting_as(&user).await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn public_registration_is_closed_by_default(app: Application) {
    app.get("/register").await.assert_not_found();
}

#[laravel::test]
async fn users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "the old password" }).await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "the old password"),
            ("password", "a brand new password"),
            ("password_confirmation", "a brand new password"),
        ])
        .await
        .assert_valid(&[]);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "a brand new password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}
