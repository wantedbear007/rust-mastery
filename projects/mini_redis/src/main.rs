mod handler;
mod resp;
mod store;

use store::Store;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let store = Store::new();
    let listener = tokio::net::TcpListener::bind("0.0.0.0:6379").await?;
    tracing::info!("Mini Redis server running on 0.0.0.0:6379");

    loop {
        let (stream, addr) = listener.accept().await?;
        tracing::info!("New connection from {}", addr);
        let store = store.clone();
        tokio::spawn(async move {
            if let Err(e) = handler::handle_connection(stream, store).await {
                tracing::error!("Connection error from {}: {}", addr, e);
            }
            tracing::info!("Connection closed from {}", addr);
        });
    }
}
