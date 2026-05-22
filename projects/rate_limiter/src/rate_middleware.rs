use axum::{
    extract::State,
    http::{Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::sync::Arc;

use crate::rate_bucket::{BucketStore, TokenBucket};

#[derive(Clone)]
pub struct RateLimiterConfig {
    pub requests_per_window: f64,
    pub window_secs: i64,
}

#[derive(Clone)]
pub struct RateLimiterState {
    pub buckets: BucketStore,
    pub config: RateLimiterConfig,
}

pub async fn rate_limit(
    State(state): State<Arc<RateLimiterState>>,
    req: Request<axum::body::Body>,
    next: Next,
) -> Response {
    let ip = req
        .headers()
        .get("X-Forwarded-For")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown")
        .to_string();

    let mut store = state.buckets.lock().await;
    let bucket = store.entry(ip.clone()).or_insert_with(|| {
        TokenBucket::new(
            state.config.requests_per_window,
            state.config.requests_per_window / state.config.window_secs as f64,
        )
    });

    let remaining = bucket.remaining();
    let refill_rate = state.config.requests_per_window / state.config.window_secs as f64;
    let reset_in = if refill_rate > 0.0 {
        (state.config.requests_per_window - remaining) / refill_rate
    } else {
        0.0
    };

    if bucket.allow() {
        let mut resp = next.run(req).await;
        resp.headers_mut().insert(
            "X-RateLimit-Remaining",
            remaining.floor().to_string().parse().unwrap(),
        );
        resp.headers_mut().insert(
            "X-RateLimit-Reset",
            reset_in.ceil().to_string().parse().unwrap(),
        );
        resp
    } else {
        let mut resp = (StatusCode::TOO_MANY_REQUESTS, "Rate limit exceeded").into_response();
        resp.headers_mut().insert(
            "X-RateLimit-Remaining",
            "0".parse().unwrap(),
        );
        resp.headers_mut().insert(
            "X-RateLimit-Reset",
            reset_in.ceil().to_string().parse().unwrap(),
        );
        resp
    }
}
