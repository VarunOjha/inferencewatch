use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::settings::{
    alerts, api_tokens, credentials, disabled_users, password, profile, retention, safeguards, signup_policy,
    user_invites, users,
};
use crate::http::handlers::{
    analytics, benchmarks, compare, endpoint_probes, endpoints, invitations, overview, registrations, sessions,
};
use crate::http::middleware::{ensure_active, require_admin};

pub fn routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
        route.get("/invite/{token}", invitations::show);
        route.post("/invite/{token}", invitations::store);
    });

    route.middleware(Authenticate).middleware(ensure_active).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/", overview::show);
        route.get("/endpoints", endpoints::index);
        route.get("/endpoints/create", endpoints::create);
        route.post("/endpoints", endpoints::store);
        route.get("/endpoints/{endpoint}", endpoints::show);
        route.patch("/endpoints/{endpoint}", endpoints::update);
        route.delete("/endpoints/{endpoint}", endpoints::destroy);
        route.post("/endpoints/{endpoint}/probes", endpoint_probes::store);
        route.get("/compare", compare::show);
        route.get("/benchmarks", benchmarks::index);
        route.post("/benchmarks", benchmarks::store);
        route.get("/benchmarks/{benchmark}", benchmarks::show);
        route.post("/benchmarks/{benchmark}/abort", benchmarks::abort);
        route.post("/benchmarks/{benchmark}/baseline", benchmarks::make_baseline);
        route.get("/benchmarks/{benchmark}/export", benchmarks::export);
        route.get("/analytics", analytics::show);

        route.get("/settings", profile::show);
        route.patch("/settings/profile", profile::update);
        route.put("/settings/password", password::update);
        route.get("/settings/alerts", alerts::show);
        route.put("/settings/alerts", alerts::update);
        route.post("/settings/alerts/test", alerts::test);
        route.get("/settings/api-tokens", api_tokens::index);
        route.post("/settings/api-tokens", api_tokens::store);
        route.delete("/settings/api-tokens/{token}", api_tokens::destroy);
        route.get("/settings/safeguards", safeguards::show);
        route.put("/settings/safeguards", safeguards::update);
        route.get("/settings/credentials", credentials::index);
        route.post("/settings/credentials", credentials::store);
        route.delete("/settings/credentials/{credential}", credentials::destroy);

        route.prefix("/settings").middleware(require_admin).group(|route| {
            route.get("/users", users::index);
            route.patch("/users/{user}", users::update);
            route.delete("/users/{user}", users::destroy);
            route.post("/users/{user}/approval", users::approve);
            route.post("/users/{user}/disabled", disabled_users::store);
            route.delete("/users/{user}/disabled", disabled_users::destroy);
            route.post("/invites", user_invites::store);
            route.delete("/invites/{invite}", user_invites::destroy);
            route.put("/signup-policy", signup_policy::update);
            route.put("/instance-pause", safeguards::pause_instance);
            route.get("/retention", retention::show);
            route.put("/retention", retention::update);
        });
    });

    route.fallback(async || laravel::abort(404));
}
