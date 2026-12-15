use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Role, User};

pub struct HandleInertiaRequests;

#[derive(Serialize)]
struct CurrentUser {
    id: u64,
    name: String,
    email: String,
    role: Role,
}

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let user = user.map(|user| CurrentUser {
            id: user.id,
            name: user.name,
            email: user.email,
            role: user.role,
        });

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => props! { user },
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
