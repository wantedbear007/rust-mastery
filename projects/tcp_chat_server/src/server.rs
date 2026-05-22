use crate::client;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::{mpsc, Mutex};
use tracing::{error, info};

/// Shared state accessible by all connected client handlers.
pub struct ServerState {
    /// Map of client write-sender channels keyed by nickname.
    pub clients: HashMap<String, mpsc::UnboundedSender<String>>,
}

/// Start the TCP chat server on the given address.
///
/// Accepts incoming connections and spawns a handler for each.
pub async fn run(addr: &str) -> anyhow::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    info!("Chat server listening on {}", addr);

    // Channel for messages from clients: (content, nickname).
    let (msg_tx, mut msg_rx) = mpsc::unbounded_channel::<(String, String)>();
    let state = Arc::new(Mutex::new(ServerState {
        clients: HashMap::new(),
    }));

    // Spawn a task to process incoming messages and broadcast to all clients.
    let state_clone = state.clone();
    let _broadcast_handle = tokio::spawn(async move {
        while let Some((content, nickname)) = msg_rx.recv().await {
            let is_join = content.ends_with("joined the chat");
            let is_leave = content.ends_with("left the chat");
            let broadcast_msg = if is_join || is_leave {
                content.clone()
            } else {
                format!("[{}] {}", nickname, content)
            };

            let clients = {
                let state = state_clone.lock().await;
                state.clients.clone()
            };

            for (_, sender) in &clients {
                if sender.send(broadcast_msg.clone()).is_err() {
                    error!("Failed to send message to a client");
                }
            }
        }
    });

    // Accept incoming connections in a loop.
    loop {
        let (stream, peer_addr) = listener.accept().await?;
        info!("New connection from {}", peer_addr);

        let state = state.clone();
        let msg_tx = msg_tx.clone();

        tokio::spawn(async move {
            // Create a channel for this client to receive broadcast messages.
            let (client_tx, client_rx) = mpsc::unbounded_channel::<String>();

            // Register the client in shared state (placeholder nickname).
            let placeholder = format!("pending-{}", peer_addr);
            {
                let mut s = state.lock().await;
                s.clients.insert(placeholder.clone(), client_tx);
            }

            // Handle the client connection.
            if let Err(e) = client::handle_client(stream, msg_tx, client_rx).await {
                error!("Client error from {}: {}", peer_addr, e);
            }

            // Unregister the client.
            let mut s = state.lock().await;
            s.clients.remove(&placeholder);
            // Also remove any entry keyed by the actual nickname.
            s.clients.retain(|k, _| !k.starts_with("pending-"));
        });
    }
}
