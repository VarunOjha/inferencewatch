use laravel::inertia::{self, HttpResponse, Inertia, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{ApiToken, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewToken {
    #[validate(required, max_length(80))]
    name: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tokens = ApiToken::query()
        .filter(ApiToken::user_id.eq(user.id))
        .order_by(ApiToken::created_at.desc())
        .get()
        .await?;

    Ok(inertia::render("settings/ApiTokens", props! { tokens }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<NewToken>,
) -> laravel::Result<HttpResponse> {
    let token = format!("{}{}", ApiToken::PREFIX, laravel::str::random(40));

    create!(ApiToken {
        user_id: user.id,
        name: &form.name,
        token_hash: ApiToken::hash(&token),
        last_four: token[token.len() - 4..].to_owned(),
    })
    .await?;

    // The plain token exists only in this one response; afterwards only its hash is known...
    Ok(inertia.flash("newToken", token).back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    inertia: Inertia,
) -> laravel::Result<HttpResponse> {
    ApiToken::query()
        .filter(ApiToken::id.eq(id) & ApiToken::user_id.eq(user.id))
        .first_or_fail()
        .await?
        .delete()
        .await?;

    Ok(inertia.flash("toast", "Token revoked.").back())
}
