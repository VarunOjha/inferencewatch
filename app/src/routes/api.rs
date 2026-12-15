use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::api;

pub fn routes(route: &mut Router) {
    route.prefix("/v1").group(|route| {
        route.get("/version", async || {
            Json(json!({ "inferencewatch": env!("CARGO_PKG_VERSION"), "api": "v1" }))
        });

        route.middleware(Authenticate::via::<ApiTokens>()).group(|route| {
            route.get("/endpoints", api::endpoints);
            route.get("/endpoints/{endpoint}", api::endpoint);
            route.get("/endpoints/{endpoint}/summary", api::summary);
            route.get("/endpoints/{endpoint}/samples", api::samples);
            route.get("/benchmarks", api::benchmarks);
            route.get("/benchmarks/{benchmark}", api::benchmark);
            route.get("/incidents", api::incidents);
        });
    });
}
