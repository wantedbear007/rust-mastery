mod rate_bucket;
mod rate_middleware;

use axum::{middleware, routing::get, Router};
use rate_middleware::{rate_limit, RateLimiterConfig, RateLimiterState};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing_subscriber::EnvFilter;

async fn protected_route() -> &'static str {
    "Hello! You are rate limited."
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let state = Arc::new(RateLimiterState {
        buckets: Arc::new(Mutex::new(HashMap::new())),
        config: RateLimiterConfig {
            requests_per_window: 10.0,
            window_secs: 60,
        },
    });

    let app = Router::new()
        .route("/", get(protected_route))
        .route_layer(middleware::from_fn_with_state(
            state,
            rate_limit,
        ));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3003")
        .await
        .expect("Failed to bind");

    tracing::info!("Rate limiter demo running on http://0.0.0.0:3003");
    axum::serve(listener, app).await.unwrap();
}
