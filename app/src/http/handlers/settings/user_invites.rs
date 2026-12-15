use laravel::inertia::{HttpResponse, Inertia};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions;
use crate::models::{Invite, Role, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewInvite {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    role: Role,
    #[validate(required, min_value(1), max_value(30))]
    days: i64,
}

pub async fn store(
    Authenticated(admin): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<NewInvite>,
) -> laravel::Result<HttpResponse> {
    if User::query().filter(User::email.eq(&form.email)).exists().await? {
        invalid!(email => "Someone with this email already has an account.");
    }

    actions::users::invite(&form.email, form.role, form.days, &admin).await?;

    Ok(inertia
        .flash("toast", format!("Invite link created for {}.", form.email))
        .back())
}

pub async fn destroy(mut invite: Invite, inertia: Inertia) -> laravel::Result<HttpResponse> {
    update!(invite {
        revoked_at: laravel::now()
    })
    .await?;

    Ok(inertia.flash("toast", "Invite revoked.").back())
}
