mod errors;
mod handlers;
mod models;
mod storage;

use axum::{
    routing::get,
    Router,
};
use handlers::*;
use std::sync::Arc;
use storage::Storage;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let storage = Arc::new(Storage::new());

    let app = Router::new()
        .route("/tasks", get(list_tasks).post(create_task))
        .route(
            "/tasks/{id}",
            get(get_task).patch(update_task).delete(delete_task),
        )
        .with_state(storage);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3004")
        .await
        .expect("Failed to bind");

    tracing::info!("Task Manager API running on http://0.0.0.0:3004");
    axum::serve(listener, app).await.unwrap();
}
