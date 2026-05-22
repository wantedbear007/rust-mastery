// ============================================================================
// REST API with Axum: Routing, Middleware, State, Error Handling
// ============================================================================
//
// Axum is a web framework built on top of Tokio, Tower, and Hyper.
// It uses a functional approach with extractors and middleware.
//
// Architecture:
//
//   Client ──HTTP──▶ Router ──▶ Middleware ──▶ Handler ──▶ Response
//                       │          │              │
//                       │          ▼              ▼
//                       │     Tower Trace    Arc<RwLock<HashMap>>
//                       │     CORS           (in-memory storage)
//                       ▼
//                   GET /health
//                   GET /api/users
//                   POST /api/users
//                   GET /api/users/:id

use std::collections::HashMap;
use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use tracing::{info, instrument};

// ═══════════════════════════════════════════════════════════════════════════
// Data Types
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
struct User {
    id: u64,
    name: String,
    email: String,
}

#[derive(Debug, Deserialize)]
struct CreateUserRequest {
    name: String,
    email: String,
}

// ═══════════════════════════════════════════════════════════════════════════
// Application State
// ═══════════════════════════════════════════════════════════════════════════
// Shared application state accessed by all handlers.
// Arc<RwLock<HashMap>> allows concurrent reads, exclusive writes.

#[derive(Clone)]
struct AppState {
    users: Arc<RwLock<HashMap<u64, User>>>,
    next_id: Arc<std::sync::atomic::AtomicU64>,
}

impl AppState {
    fn new() -> Self {
        Self {
            users: Arc::new(RwLock::new(HashMap::new())),
            next_id: Arc::new(std::sync::atomic::AtomicU64::new(1)),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Error Handling
// ═══════════════════════════════════════════════════════════════════════════

/// Unified error type for the API.
/// Implements IntoResponse so it can be returned directly from handlers.
enum ApiError {
    NotFound(String),
    BadRequest(String),
    Internal(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            ApiError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            ApiError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };

        let body = serde_json::json!({ "error": message });
        (status, Json(body)).into_response()
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Handlers
// ═══════════════════════════════════════════════════════════════════════════

/// GET /health - Simple health check endpoint.
#[instrument]
async fn health_check() -> impl IntoResponse {
    info!("Health check requested");
    Json(serde_json::json!({
        "status": "ok",
        "service": "axum-demo-api",
        "version": "0.1.0"
    }))
}

/// GET /api/users - List all users.
#[instrument(skip(state))]
async fn list_users(State(state): State<AppState>) -> Result<Json<Vec<User>>, ApiError> {
    info!("Listing all users");

    let users = state.users.read().await;
    let mut users_vec: Vec<User> = users.values().cloned().collect();
    users_vec.sort_by_key(|u| u.id);

    Ok(Json(users_vec))
}

/// POST /api/users - Create a new user.
#[instrument(skip(state))]
async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<User>), ApiError> {
    info!("Creating user: {} <{}>", payload.name, payload.email);

    // Validate input
    if payload.name.trim().is_empty() {
        return Err(ApiError::BadRequest("Name cannot be empty".into()));
    }
    if payload.email.trim().is_empty() || !payload.email.contains('@') {
        return Err(ApiError::BadRequest("Invalid email address".into()));
    }

    let id = state.next_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let user = User {
        id,
        name: payload.name,
        email: payload.email,
    };

    let mut users = state.users.write().await;
    users.insert(id, user.clone());

    info!("Created user: id={}", user.id);
    Ok((StatusCode::CREATED, Json(user)))
}

/// GET /api/users/:id - Get a user by ID.
#[instrument(skip(state))]
async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<User>, ApiError> {
    info!("Fetching user: id={id}");

    let users = state.users.read().await;
    match users.get(&id) {
        Some(user) => Ok(Json(user.clone())),
        None => Err(ApiError::NotFound(format!("User with id {id} not found"))),
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Router Setup
// ═══════════════════════════════════════════════════════════════════════════

fn build_router(state: AppState) -> Router {
    // Build the router with all our routes.
    Router::new()
        // Health check
        .route("/health", get(health_check))
        // User CRUD
        .route("/api/users", get(list_users).post(create_user))
        .route("/api/users/:id", get(get_user))
        // Shared application state
        .with_state(state)
        // Middleware layers (added via .layer() on the Router)
        // Note: tower-http CORS and Trace are added in main()
}

// ═══════════════════════════════════════════════════════════════════════════
// MAIN
// ═══════════════════════════════════════════════════════════════════════════

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing with structured logging.
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .compact()
        .init();

    println!("═══ REST API with Axum ═══");
    println!("Endpoints:");
    println!("  GET   /health        - Health check");
    println!("  GET   /api/users     - List all users");
    println!("  POST  /api/users     - Create a user");
    println!("  GET   /api/users/:id - Get a user by ID");
    println!();

    // Initialize application state.
    let state = AppState::new();

    // Add some seed data for testing.
    {
        let mut users = state.users.write().await;
        users.insert(
            1,
            User {
                id: 1,
                name: "Alice".into(),
                email: "alice@example.com".into(),
            },
        );
        users.insert(
            2,
            User {
                id: 2,
                name: "Bob".into(),
                email: "bob@example.com".into(),
            },
        );
    } // RwLock write guard dropped here.
    state.next_id.fetch_add(2, std::sync::atomic::Ordering::Relaxed);

    // Build the router and apply middleware.
    let app = build_router(state)
        // Tower tracing middleware: logs request/response info.
        .layer(tower_http::trace::TraceLayer::new_for_http())
        // CORS middleware: allows cross-origin requests.
        .layer(
            tower_http::cors::CorsLayer::new()
                .allow_origin(tower_http::cors::Any)
                .allow_methods(tower_http::cors::Any)
                .allow_headers(tower_http::cors::Any),
        );

    // Bind to address and start serving.
    let addr = "0.0.0.0:3000";
    println!("Server starting on http://{addr}");
    println!("Try:");
    println!("  curl http://localhost:3000/health");
    println!("  curl http://localhost:3000/api/users");
    println!("  curl -X POST http://localhost:3000/api/users \\");
    println!("    -H 'Content-Type: application/json' \\");
    println!("    -d '{{\"name\":\"Charlie\",\"email\":\"charlie@example.com\"}}'");
    println!("  curl http://localhost:3000/api/users/3");
    println!("  curl http://localhost:3000/api/users/999");
    println!();
    println!("Press Ctrl+C to stop the server.");

    // Start the server with graceful shutdown.
    let listener = tokio::net::TcpListener::bind(addr).await?;

    // Serve with graceful shutdown on Ctrl+C.
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    println!("Server shut down gracefully.");
    Ok(())
}

/// Waits for Ctrl+C (SIGINT) for graceful shutdown.
async fn shutdown_signal() {
    match tokio::signal::ctrl_c().await {
        Ok(()) => {
            info!("Shutdown signal received, stopping server...");
        }
        Err(e) => {
            eprintln!("Failed to listen for Ctrl+C: {e}");
        }
    }
}
