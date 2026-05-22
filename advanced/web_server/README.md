# Web Server with Axum

## Module Overview

This module builds a production-grade web server using **Axum**, the most popular Rust web framework. Axum leverages the Tower ecosystem for middleware, Tokio for async execution, and uses a unique extractor-based design for request handling. You'll learn routing, state management, middleware, error handling, and response serialization.

## Theory

### The Axum Architecture

Axum is built on three pillars:

1. **Tower** — A generic middleware framework providing layers, services, and the `Service` trait
2. **Tokio** — The async runtime for concurrent request handling
3. **Hyper** — The low-level HTTP implementation

```
Request → Middleware Layer 1 → Middleware Layer 2 → Router → Handler
                                                              │
Response ← Middleware Layer 1 ← Middleware Layer 2 ←──────────┘
```

### Routing

Define routes with method, path, and handler:

```rust
use axum::{
    routing::{get, post},
    Router,
};

async fn hello() -> &'static str {
    "Hello, world!"
}

async fn create_user() -> &'static str {
    "User created"
}

let app = Router::new()
    .route("/", get(hello))
    .route("/users", post(create_user));
```

### Extractors

Axum uses **extractors** to pull data from requests. Extractors implement `FromRequestParts` or `FromRequest`:

```rust
use axum::{
    extract::{Path, Query, Json, State},
    http::StatusCode,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct UserParams {
    name: String,
    age: Option<u32>,
}

async fn get_user(Path(id): Path<u64>) -> String {
    format!("User {id}")
}

async fn search(Query(params): Query<UserParams>) -> String {
    format!("Searching for {} (age {:?})", params.name, params.age)
}

async fn create_user(Json(payload): Json<UserParams>) -> (StatusCode, Json<User>) {
    // Convert payload and return
    (StatusCode::CREATED, Json(User { /* ... */ }))
}
```

### Shared State

Application state is shared via the `State` extractor. Internally, Axum uses `Arc`:

```rust
use std::sync::Arc;
use axum::extract::State;

#[derive(Clone)]
struct AppState {
    db_pool: sqlx::Pool<sqlx::Sqlite>,
    config: AppConfig,
}

async fn get_users(
    State(state): State<AppState>,
) -> Json<Vec<User>> {
    let users = sqlx::query_as::<_, User>("SELECT * FROM users")
        .fetch_all(&state.db_pool)
        .await
        .unwrap();
    Json(users)
}

let state = AppState { /* ... */ };

let app = Router::new()
    .route("/users", get(get_users))
    .with_state(state);
```

### Middleware

Axum uses Tower middleware for cross-cutting concerns:

```rust
use tower_http::{
    compression::CompressionLayer,
    trace::TraceLayer,
    cors::CorsLayer,
    timeout::TimeoutLayer,
};
use std::time::Duration;

let app = Router::new()
    .route("/", get(handler))
    .layer(TraceLayer::new_for_http())   // request logging
    .layer(CompressionLayer::new())      // gzip/brotli
    .layer(CorsLayer::permissive())      // CORS headers
    .layer(TimeoutLayer::new(Duration::from_secs(30))); // timeout
```

Custom middleware:

```rust
use axum::{
    middleware::{self, Next},
    response::Response,
    http::Request,
};

async fn auth_middleware<B>(
    mut req: Request<B>,
    next: Next<B>,
) -> Result<Response, StatusCode> {
    let token = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // Validate token, inject user into request extensions
    req.extensions_mut().insert(User { /* ... */ });

    Ok(next.run(req).await)
}

let app = Router::new()
    .route("/protected", get(protected_handler))
    .layer(middleware::from_fn(auth_middleware));
```

### Error Handling

Axum handlers can return `Result` types. Using a unified error type prevents repeated `unwrap()` calls:

```rust
use axum::{response::IntoResponse, http::StatusCode};

#[derive(Debug)]
enum AppError {
    NotFound(String),
    Unauthorized,
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized".into()),
            AppError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };
        (status, Json(serde_json::json!({ "error": message }))).into_response()
    }
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        AppError::Internal(err.to_string())
    }
}

async fn get_user(Path(id): Path<u64>) -> Result<Json<User>, AppError> {
    let user = find_user(id).await.map_err(AppError::NotFound)?;
    Ok(Json(user))
}
```

## Common Mistakes

1. **State not Clone** — Axum's `State` requires `Clone` because the `Router` clones state for each request.
2. **Blocking in handlers** — Long CPU-bound operations block the entire Tokio worker thread. Use `tokio::task::spawn_blocking` for CPU work.
3. **Not handling extractor order** — Extractors consume request parts. The order matters — `Json` and `Query` cannot both be in the same handler function signature directly.
4. **Missing CORS for frontend apps** — Browsers reject cross-origin requests without proper CORS headers.
5. **Ignoring graceful shutdown** — Always listen for `SIGTERM`/`SIGINT` to drain in-flight requests.

## Related Modules

- **async_tokio** — The async runtime powering Axum
- **tcp_server** — The TCP layer underneath HTTP
- **database** — Database access for web API backends
- **serialization** — Serde for JSON request/response bodies
- **websocket** — WebSocket endpoints alongside HTTP routes

## Learning Outcomes

- Build a web server with Axum using routing, state, and extractors
- Implement middleware for auth, logging, and CORS
- Handle errors with a unified error type
- Share application state across handlers
- Combine Axum with databases and other services

## Interview Questions

1. How does Axum differ from other Rust web frameworks (Actix, Rocket)?
2. What are extractors and how do they work?
3. How does Axum share state across handlers?
4. Explain the Tower middleware architecture.
5. How would you implement authentication middleware?
6. How do you handle graceful shutdown in an Axum server?
7. What's the advantage of Axum's `IntoResponse` trait?

## Keywords

`Axum`, `web server`, `HTTP`, `Router`, `extractor`, `Json`, `Path`, `Query`, `State`, `middleware`, `Tower`, `tower-http`, `CORS`, `TraceLayer`, `CompressionLayer`, `IntoResponse`, `error handling`, `hyper`, `tokio`, `async`, `routing`, `REST`, `API`
