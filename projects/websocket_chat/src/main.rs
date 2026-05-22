mod room;
mod ws;

use axum::{
    extract::ws::WebSocketUpgrade,
    extract::{Query, State},
    response::IntoResponse,
    routing::get,
    Router,
};
use room::ChatRoomManager;
use serde::Deserialize;
use std::sync::Arc;
use tracing_subscriber::EnvFilter;

#[derive(Deserialize)]
struct ConnectionParams {
    username: String,
    room: Option<String>,
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(params): Query<ConnectionParams>,
    State(manager): State<Arc<ChatRoomManager>>,
) -> impl IntoResponse {
    let username = params.username;
    let room = params.room.unwrap_or_else(|| "general".to_string());
    ws.on_upgrade(move |socket| ws::handle_socket(socket, username, room, manager))
}

async fn health() -> impl IntoResponse {
    axum::Json(serde_json::json!({"status": "ok"}))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let manager = Arc::new(ChatRoomManager::new());

    let app = Router::new()
        .route("/health", get(health))
        .route("/ws", get(ws_handler))
        .with_state(manager);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3002")
        .await
        .expect("Failed to bind");

    tracing::info!("WebSocket chat server running on ws://0.0.0.0:3002/ws");
    axum::serve(listener, app).await.unwrap();
}
