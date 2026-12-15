use laravel::console::{Console, command};
use laravel::model::{create, update};

use crate::config::instance::Instance;
use crate::models::{Role, User, UserStatus};

const MIN_PASSWORD_LENGTH: usize = 12;

/// Create the first admin from IW_ADMIN_EMAIL and IW_ADMIN_PASSWORD when no admin exists.
#[command("admin:ensure")]
pub async fn ensure_admin(console: &mut Console) -> laravel::Result<u8> {
    if User::query().filter(User::role.eq(Role::Admin)).exists().await? {
        console.info("An admin already exists. IW_ADMIN_EMAIL and IW_ADMIN_PASSWORD were ignored.");

        return Ok(0);
    }

    let config = laravel::config();
    let instance = config.section::<Instance>();

    let (Some(email), Some(password)) = (&instance.admin_email, &instance.admin_password) else {
        console.error("No admin exists. Set IW_ADMIN_EMAIL and IW_ADMIN_PASSWORD, then start again.");

        return Ok(1);
    };

    if password.chars().count() < MIN_PASSWORD_LENGTH {
        console.error(format!(
            "IW_ADMIN_PASSWORD must be at least {MIN_PASSWORD_LENGTH} characters."
        ));

        return Ok(1);
    }

    let email = email.trim().to_lowercase();

    match User::query().filter(User::email.eq(&email)).first().await? {
        Some(mut user) => {
            update!(user {
                role: Role::Admin,
                status: UserStatus::Active
            })
            .await?;
        }
        None => {
            create!(User {
                name: "Admin",
                email: &email,
                email_verified_at: laravel::now(),
                password: password.as_str(),
                role: Role::Admin,
            })
            .await?;
        }
    }

    console.success(format!("Admin `{email}` is ready."));

    Ok(0)
}

/// Set a new password for an account, for when an admin is locked out.
#[command("admin:reset-password")]
pub async fn reset_password(
    /// Email of the account.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(mut user) = User::query()
        .filter(User::email.eq(email.trim().to_lowercase()))
        .first()
        .await?
    else {
        console.error(format!("No account has the email `{email}`."));

        return Ok(1);
    };

    let password = console.password("New password").required(true).await?;

    if password.chars().count() < MIN_PASSWORD_LENGTH {
        console.error(format!(
            "The password must be at least {MIN_PASSWORD_LENGTH} characters."
        ));

        return Ok(1);
    }

    update!(user {
        password: password.as_str(),
        status: UserStatus::Active
    })
    .await?;

    console.success(format!("Password changed for `{}`.", user.email));

    Ok(0)
}
