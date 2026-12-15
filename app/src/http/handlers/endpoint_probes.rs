use laravel::inertia::{HttpResponse, Inertia};
use laravel::prelude::*;

use crate::actions;
use crate::jobs::RunProbe;
use crate::models::{Endpoint, User};

/// "Probe now": queue one probe, unless a safeguard would block it.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
    inertia: Inertia,
) -> laravel::Result<HttpResponse> {
    let endpoint = Endpoint::owned(&user, id).await?;

    if let Some(blocked) = actions::probes::blocked(&endpoint, &user).await? {
        return Ok(inertia.flash("toast", blocked.message()).back());
    }

    RunProbe {
        endpoint_id: endpoint.id,
        manual: true,
    }
    .dispatch()
    .await?;

    Ok(inertia
        .flash("toast", "Probe queued. The result appears here in a few seconds.")
        .back())
}
