// ============================================================================
// WebSocket Echo Server with tokio-tungstenite
// ============================================================================
//
// WebSocket provides full-duplex communication over a single TCP connection.
// Unlike HTTP (request-response), WebSocket allows the server to push data
// to clients at any time.
//
// Protocol upgrade:
//
//   Client                          Server
//     │                               │
//     │── HTTP GET (Upgrade: ws) ────▶│
//     │                               │── HTTP 101 Switching Protocols
//     │◀── Upgrade accepted ──────────│
//     │                               │
//     │── WebSocket message ────────▶│
//     │◀── Echo (or broadcast) ──────│
//     │── Ping ────────────────────▶│
//     │◀── Pong ────────────────────│
//     │── Close ──────────────────▶│
//     │                               │
//
// This server demonstrates:
//   - TCP listener + WebSocket upgrade
//   - Message reading and echoing
//   - Ping/pong handling (automatic with tungstenite)
//   - Disconnection handling
//   - Broadcasting to all connected clients
//   - Structured logging with tracing

use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::Result;
use futures_util::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;
use tracing::{error, info, info_span, warn, Instrument};

// ═══════════════════════════════════════════════════════════════════════════
// Types
// ═══════════════════════════════════════════════════════════════════════════

/// A message that can be broadcast to all connected clients.
#[derive(Debug, Clone)]
enum BroadcastMessage {
    /// A text message from a client (to be relayed).
    Text { sender: SocketAddr, content: String },
    /// A server notification.
    Notification(String),
}

/// Global active connection counter.
static CONNECTION_COUNT: AtomicUsize = AtomicUsize::new(0);

// ═══════════════════════════════════════════════════════════════════════════
// Connection Handling
// ═══════════════════════════════════════════════════════════════════════════

/// Handles a single WebSocket connection.
///
/// The function:
///   1. Upgrades the TCP stream to WebSocket
///   2. Reads incoming messages in a loop
///   3. Echoes messages back to the sender
///   4. Broadcasts messages to all other clients
///   5. Handles ping/pong automatically
///   6. Handles disconnection cleanly
async fn handle_connection(
    stream: TcpStream,
    peer: SocketAddr,
    broadcast_tx: broadcast::Sender<BroadcastMessage>,
    mut broadcast_rx: broadcast::Receiver<BroadcastMessage>,
) -> Result<()> {
    let prev = CONNECTION_COUNT.fetch_add(1, Ordering::Relaxed);
    info!(%peer, active = prev + 1, "New WebSocket connection");

    let span = info_span!("websocket", %peer);

    async {
        // Perform the WebSocket upgrade (handshake).
        // This sends the HTTP 101 Switching Protocols response.
        let mut ws_stream = tokio_tungstenite::accept_async(stream).await?;
        info!("WebSocket upgrade complete");

        // Notify all other clients about the new connection.
        let _ = broadcast_tx.send(BroadcastMessage::Notification(format!(
            "{peer} joined the chat"
        )));

        // Main message loop.
        loop {
            tokio::select! {
                // Read messages from the WebSocket.
                msg = ws_stream.next() => {
                    match msg {
                        Some(Ok(tokio_tungstenite::tungstenite::Message::Text(text))) => {
                            info!(%peer, len = text.len(), "Received text message");

                            // Echo back to the sender.
                            let echo = format!("Echo: {text}");
                            let echo_msg = tokio_tungstenite::tungstenite::Message::Text(echo.into());
                            if let Err(e) = ws_stream.send(echo_msg).await {
                                warn!(%peer, error = %e, "Failed to send echo");
                                break;
                            }

                            // Broadcast to ALL other clients.
                            let bm = BroadcastMessage::Text {
                                sender: peer,
                                content: text,
                            };
                            let _ = broadcast_tx.send(bm);
                        }

                        Some(Ok(tokio_tungstenite::tungstenite::Message::Binary(data))) => {
                            info!(%peer, len = data.len(), "Received binary message");
                            // Echo binary data back.
                            let echo_msg = tokio_tungstenite::tungstenite::Message::Binary(data);
                            if let Err(e) = ws_stream.send(echo_msg).await {
                                warn!(%peer, error = %e, "Failed to echo binary");
                                break;
                            }
                        }

                        Some(Ok(tokio_tungstenite::tungstenite::Message::Ping(_data))) => {
                            // Tungstenite handles pong responses automatically.
                            // We just log it for observability.
                            info!(%peer, "Received ping (pong auto-sent)");
                        }

                        Some(Ok(tokio_tungstenite::tungstenite::Message::Pong(_))) => {
                            // Pong responses are handled automatically.
                            tracing::debug!("Received pong");
                        }

                        Some(Ok(tokio_tungstenite::tungstenite::Message::Close(frame))) => {
                            info!(%peer, ?frame, "Client sent close frame");
                            break;
                        }

                        Some(Err(e)) => {
                            warn!(%peer, error = %e, "WebSocket error");
                            break;
                        }

                        Some(Ok(_)) => {
                            // Ignore Frame variants from tokio-tungstenite.
                        }

                        None => {
                            // Stream ended (connection closed).
                            info!(%peer, "WebSocket stream ended");
                            break;
                        }
                    }
                }

                // Receive broadcast messages from other clients.
                broadcast_result = broadcast_rx.recv() => {
                    match broadcast_result {
                        Ok(BroadcastMessage::Text { sender, content }) => {
                            if sender != peer {
                                // Relay to this client.
                                let relay = format!("[{}] {content}", sender);
                                let relay_msg = tokio_tungstenite::tungstenite::Message::Text(relay.into());
                                if let Err(e) = ws_stream.send(relay_msg).await {
                                    warn!(%peer, error = %e, "Failed to relay broadcast");
                                    break;
                                }
                            }
                        }
                        Ok(BroadcastMessage::Notification(msg)) => {
                            let notif = tokio_tungstenite::tungstenite::Message::Text(format!("[System] {msg}").into());
                            if let Err(e) = ws_stream.send(notif).await {
                                warn!(%peer, error = %e, "Failed to send notification");
                                break;
                            }
                        }
                        Err(broadcast::error::RecvError::Closed) => {
                            info!("Broadcast channel closed");
                            break;
                        }
                        Err(broadcast::error::RecvError::Lagged(n)) => {
                            warn!(%peer, lagged = n, "Broadcast receiver lagged");
                            // Continue - we missed some messages but the connection is alive.
                        }
                    }
                }
            }
        }

        // Cleanup: notify others about disconnection.
        let _ = broadcast_tx.send(BroadcastMessage::Notification(format!(
            "{peer} disconnected"
        )));

        let remaining = CONNECTION_COUNT.fetch_sub(1, Ordering::Relaxed) - 1;
        info!(%peer, active = remaining, "WebSocket connection closed");
        Ok(())
    }
    .instrument(span)
    .await
}

// ═══════════════════════════════════════════════════════════════════════════
// Server Loop
// ═══════════════════════════════════════════════════════════════════════════

async fn run_server(addr: &str) -> Result<()> {
    let listener = TcpListener::bind(addr).await?;
    info!("WebSocket server listening on ws://{addr}");

    // Broadcast channel: all connected clients receive messages.
    let (broadcast_tx, _) = broadcast::channel::<BroadcastMessage>(256);

    loop {
        match listener.accept().await {
            Ok((stream, peer)) => {
                let tx = broadcast_tx.clone();
                let rx = broadcast_tx.subscribe();

                tokio::spawn(async move {
                    if let Err(e) = handle_connection(stream, peer, tx, rx).await {
                        warn!(%peer, error = %e, "Connection handler error");
                    }
                });
            }
            Err(e) => {
                error!("Accept error: {e}");
                tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            }
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Simple Client for Testing
// ═══════════════════════════════════════════════════════════════════════════

/// Connects to the WebSocket server, sends a message, and reads responses.
async fn run_client(server_url: &str, message: &str) -> Result<()> {
    use tokio_tungstenite::connect_async;

    info!("Connecting to {server_url}...");
    let (ws_stream, _response) = connect_async(server_url).await?;
    info!("Connected!");

    let (mut write, mut read) = ws_stream.split();

    // Send a text message.
    let msg = tokio_tungstenite::tungstenite::Message::Text(message.into());
    write.send(msg).await?;
    info!("Sent: {message}");

    // Read responses for a short time.
    for _ in 0..3 {
        match read.next().await {
            Some(Ok(tokio_tungstenite::tungstenite::Message::Text(text))) => {
                info!("Received: {text}");
            }
            Some(Ok(tokio_tungstenite::tungstenite::Message::Close(_))) => {
                info!("Server closed connection");
                break;
            }
            Some(Ok(_)) => {} // Ignore ping/pong/binary
            Some(Err(e)) => {
                warn!("Error: {e}");
                break;
            }
            None => break,
        }
    }

    // Close the connection.
    let _ = write.close().await;
    info!("Connection closed.");

    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════
// MAIN
// ═══════════════════════════════════════════════════════════════════════════

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .without_time()
        .compact()
        .init();

    println!("═══ WebSocket Echo Server ═══");
    println!("Features: echo, broadcast, ping/pong, graceful disconnect");
    println!();

    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("server");

    match mode {
        "server" => {
            let addr = args.get(2).map(|s| s.as_str()).unwrap_or("0.0.0.0:9000");
            println!("Server: ws://{addr}");
            println!("Open multiple terminals and connect with:");
            println!("  cargo run -p advanced-websocket -- client ws://{addr}/ \"Hello!\"");
            run_server(addr).await?;
        }
        "client" => {
            let url = args.get(2).expect("Usage: client <url> <message>");
            let msg = args.get(3).map(|s| s.as_str()).unwrap_or("Hello!");
            run_client(url, msg).await?;
        }
        other => {
            eprintln!("Unknown mode: {other}. Use 'server' or 'client'.");
            eprintln!();
            eprintln!("  Server: cargo run -p advanced-websocket -- server [addr]");
            eprintln!("  Client: cargo run -p advanced-websocket -- client <url> <message>");
        }
    }

    Ok(())
}
