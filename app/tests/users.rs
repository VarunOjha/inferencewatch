use app::actions;
use app::models::{Invite, Role, SignupMode, User, UserStatus};
use laravel::testing::prelude::*;

#[laravel::test]
async fn members_cannot_open_user_management(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.get("/settings/users").acting_as(&member).await.assert_forbidden();
    app.post("/settings/invites")
        .acting_as(&member)
        .form([("email", "new@example.com"), ("role", "member"), ("days", "7")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_see_users_and_pending_invites(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    actions::users::invite("lena@example.com", Role::Member, 7, &admin).await?;

    app.get("/settings/users")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("settings/Users")
        .has("users")
        .has("invites");

    Ok(())
}

#[laravel::test]
async fn an_admin_can_invite_someone_who_then_registers(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/settings/invites")
        .acting_as(&admin)
        .form([("email", "Lena@Example.com"), ("role", "member"), ("days", "7")])
        .await
        .assert_valid(&[]);

    let invite = Invite::query()
        .filter(Invite::email.eq("lena@example.com"))
        .first_or_fail()
        .await?;
    let url = format!("/invite/{}", invite.token.as_str());

    app.get(&url)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/AcceptInvite");

    app.post(&url)
        .form([
            ("name", "Lena"),
            ("password", "a long enough password"),
            ("password_confirmation", "a long enough password"),
        ])
        .await
        .assert_redirect_to("/");

    let lena = User::query()
        .filter(User::email.eq("lena@example.com"))
        .first_or_fail()
        .await?;
    assert_eq!(lena.role, Role::Member);
    assert_eq!(lena.status, UserStatus::Active);

    app.get(&url).await.assert_inertia().component("auth/InviteInvalid");

    Ok(())
}

#[laravel::test]
async fn revoked_and_expired_invites_do_not_work(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let revoked = actions::users::invite("a@example.com", Role::Member, 7, &admin).await?;
    let expiring = actions::users::invite("b@example.com", Role::Member, 1, &admin).await?;

    app.delete(format!("/settings/invites/{}", revoked.id))
        .acting_as(&admin)
        .await
        .assert_valid(&[]);
    app.get(format!("/invite/{}", revoked.token.as_str()))
        .await
        .assert_inertia()
        .component("auth/InviteInvalid");

    app.travel(2.days());
    app.get(format!("/invite/{}", expiring.token.as_str()))
        .await
        .assert_inertia()
        .component("auth/InviteInvalid");

    Ok(())
}

#[laravel::test]
async fn an_unknown_invite_token_shows_the_invalid_page(app: Application) {
    app.get("/invite/not-a-real-token")
        .await
        .assert_inertia()
        .component("auth/InviteInvalid");
}

#[laravel::test]
async fn an_admin_can_disable_and_enable_a_user(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;
    let url = format!("/settings/users/{}/disabled", member.id);

    app.post(&url).acting_as(&admin).await;
    assert_eq!(User::find_or_fail(member.id).await?.status, UserStatus::Disabled);

    app.delete(&url).acting_as(&admin).await;
    assert_eq!(User::find_or_fail(member.id).await?.status, UserStatus::Active);

    Ok(())
}

#[laravel::test]
async fn an_admin_cannot_disable_demote_or_remove_themselves(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post(format!("/settings/users/{}/disabled", admin.id))
        .acting_as(&admin)
        .await
        .assert_unprocessable();
    app.delete(format!("/settings/users/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_unprocessable();
    app.patch(format!("/settings/users/{}", admin.id))
        .acting_as(&admin)
        .form([("role", "member")])
        .await
        .assert_invalid(&["role"]);

    let admin = User::find_or_fail(admin.id).await?;
    assert!(admin.is_admin() && admin.is_active());

    Ok(())
}

#[laravel::test]
async fn an_admin_can_change_a_role_and_remove_a_user(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;
    let url = format!("/settings/users/{}", member.id);

    app.patch(&url)
        .acting_as(&admin)
        .form([("role", "admin")])
        .await
        .assert_valid(&[]);
    assert!(User::find_or_fail(member.id).await?.is_admin());

    app.delete(&url).acting_as(&admin).await;
    app.assert_model_missing(&member).await;

    Ok(())
}

#[laravel::test]
async fn sign_up_with_approval_creates_a_pending_user(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put("/settings/signup-policy")
        .acting_as(&admin)
        .form([("mode", "approval")])
        .await
        .assert_valid(&[]);
    assert_eq!(SignupMode::current().await?, SignupMode::Approval);

    app.post("/register")
        .form([
            ("name", "Sam"),
            ("email", "sam@example.com"),
            ("password", "a long enough password"),
            ("password_confirmation", "a long enough password"),
        ])
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    let sam = User::query()
        .filter(User::email.eq("sam@example.com"))
        .first_or_fail()
        .await?;
    assert_eq!(sam.status, UserStatus::Pending);

    app.post(format!("/settings/users/{}/approval", sam.id))
        .acting_as(&admin)
        .await;
    assert_eq!(User::find_or_fail(sam.id).await?.status, UserStatus::Active);

    Ok(())
}
