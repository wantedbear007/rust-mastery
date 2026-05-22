use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::Utc;
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct User {
    id: String,
    email: String,
    password_hash: String,
    created_at: String,
}

#[derive(Debug, Deserialize)]
struct RegisterRequest {
    email: String,
    password: String,
}

#[derive(Debug, Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    email: String,
    exp: usize,
    iat: usize,
}

type UserStore = Arc<Mutex<HashMap<String, User>>>;

#[derive(Clone)]
struct AppState {
    store: UserStore,
    jwt_secret: String,
}

const JWT_EXPIRATION_SECS: usize = 86400;

async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> impl IntoResponse {
    if req.email.is_empty() || req.password.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Email and password required"})),
        );
    }

    let password_hash = match hash(&req.password, DEFAULT_COST) {
        Ok(h) => h,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Failed to hash password"})),
            );
        }
    };

    let user = User {
        id: uuid::Uuid::new_v4().to_string(),
        email: req.email.clone(),
        password_hash,
        created_at: Utc::now().to_rfc3339(),
    };

    let mut store = state.store.lock().await;
    if store.contains_key(&user.email) {
        return (
            StatusCode::CONFLICT,
            Json(serde_json::json!({"error": "Email already registered"})),
        );
    }

    let user_id = user.id.clone();
    store.insert(user.email.clone(), user);

    let claims = Claims {
        sub: user_id.clone(),
        email: req.email,
        exp: Utc::now().timestamp() as usize + JWT_EXPIRATION_SECS,
        iat: Utc::now().timestamp() as usize,
    };

    let token = match encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(state.jwt_secret.as_bytes()),
    ) {
        Ok(t) => t,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Failed to generate token"})),
            );
        }
    };

    (
        StatusCode::CREATED,
        Json(serde_json::json!({"token": token, "user_id": user_id})),
    )
}

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> impl IntoResponse {
    let store = state.store.lock().await;
    let user = match store.get(&req.email) {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": "Invalid email or password"})),
            );
        }
    };

    match verify(&req.password, &user.password_hash) {
        Ok(true) => {}
        _ => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({"error": "Invalid email or password"})),
            );
        }
    }

    let claims = Claims {
        sub: user.id.clone(),
        email: req.email,
        exp: Utc::now().timestamp() as usize + JWT_EXPIRATION_SECS,
        iat: Utc::now().timestamp() as usize,
    };

    let token = match encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(state.jwt_secret.as_bytes()),
    ) {
        Ok(t) => t,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": "Failed to generate token"})),
            );
        }
    };

    (
        StatusCode::OK,
        Json(serde_json::json!({"token": token, "user_id": user.id})),
    )
}

async fn health() -> impl IntoResponse {
    Json(serde_json::json!({"status": "ok"}))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let state = AppState {
        store: Arc::new(Mutex::new(HashMap::new())),
        jwt_secret: "my-secret-key-change-in-production".to_string(),
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001")
        .await
        .expect("Failed to bind");

    tracing::info!("Auth service running on http://0.0.0.0:3001");
    axum::serve(listener, app).await.unwrap();
}
