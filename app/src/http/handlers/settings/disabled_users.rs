use laravel::inertia::{HttpResponse, Inertia};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{User, UserStatus};

pub async fn store(
    Authenticated(admin): Authenticated<User>,
    mut user: User,
    inertia: Inertia,
) -> laravel::Result<HttpResponse> {
    if user.id == admin.id {
        laravel::abort!(422, "You cannot disable your own account.");
    }

    update!(user {
        status: UserStatus::Disabled
    })
    .await?;

    Ok(inertia.flash("toast", format!("{} was disabled.", user.name)).back())
}

pub async fn destroy(mut user: User, inertia: Inertia) -> laravel::Result<HttpResponse> {
    update!(user {
        status: UserStatus::Active
    })
    .await?;

    Ok(inertia.flash("toast", format!("{} was enabled.", user.name)).back())
}
