use laravel::inertia::{self, HttpResponse, Inertia, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Credential, Endpoint, Provider, User};
use crate::services::openrouter;

#[laravel::input]
#[validate(authenticated)]
pub struct NewCredential {
    #[validate(required)]
    provider: Provider,
    #[validate(required, max_length(80))]
    label: String,
    #[validate(required, min_length(8), max_length(500))]
    secret: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let credentials = Credential::query()
        .filter(Credential::user_id.eq(user.id))
        .order_by(Credential::created_at.asc())
        .get()
        .await?;

    Ok(inertia::render("settings/Credentials", props! { credentials }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    inertia: Inertia,
    Valid(form): Valid<NewCredential>,
) -> laravel::Result<HttpResponse> {
    let secret = form.secret.trim();

    if form.provider == Provider::Openrouter && !openrouter::key_is_valid(secret).await? {
        invalid!(secret => "OpenRouter did not accept this key.");
    }

    create!(Credential {
        user_id: user.id,
        provider: form.provider,
        label: &form.label,
        secret: secret,
        last_four: Credential::last_four_of(secret),
    })
    .await?;

    Ok(inertia
        .flash(
            "toast",
            "Credential saved. The key is encrypted and will not be shown again.",
        )
        .back())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    inertia: Inertia,
) -> laravel::Result<HttpResponse> {
    let credential = Credential::owned(&user, id).await?;
    let in_use = Endpoint::query()
        .filter(Endpoint::credential_id.eq(credential.id))
        .count()
        .await?;

    if in_use > 0 {
        laravel::abort!(
            422,
            "{in_use} endpoint(s) still use this credential. Move or delete them first."
        );
    }

    credential.delete().await?;

    Ok(inertia.flash("toast", "Credential removed.").back())
}
