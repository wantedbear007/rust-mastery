// ============================================================================
// TCP Echo Server with Tokio: Connections, Buffering, Graceful Shutdown
// ============================================================================
//
// A production-quality TCP echo server demonstrating:
//   - Connection acceptance and per-connection tasks
//   - Buffered I/O with BufReader
//   - Graceful shutdown with ctrl+c handling
//   - Connection tracking with AtomicUsize
//   - Structured logging with tracing
//   - Per-connection error isolation (one bad client doesn't crash the server)
//
// Architecture:
//
//   ┌──────────────────────────────────────────┐
//   │            TCP Echo Server                │
//   │                                           │
//   │  ┌──────────┐    ┌──────────────────┐    │
//   │  │  Ctrl+C  │───▶│ Shutdown Signal   │    │
//   │  │  Handler │    │ (tokio::signal)   │    │
//   │  └──────────┘    └────────┬─────────┘    │
//   │                           │               │
//   │  ┌──────────┐            │               │
//   │  │ Listener │────────────┼─────────┐     │
//   │  │ Accept   │            │         │     │
//   │  │ Loop     │    ┌───────▼────┐   │     │
//   │  └────┬─────┘    │ Connection │   │     │
//   │       │          │ Counter    │   │     │
//   │  ┌────▼─────┐    │(AtomicUsize)│   │     │
//   │  │  Task 1  │    └────────────┘   │     │
//   │  │ (echo)   │                     │     │
//   │  ├──────────┤                     │     │
//   │  │  Task 2  │                     │     │
//   │  │ (echo)   │                     │     │
//   │  ├──────────┤                     │     │
//   │  │  Task N  │                     │     │
//   │  └──────────┘                     │     │
//   └───────────────────────────────────┘

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use anyhow::Result;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;
use tracing::{error, info, info_span, warn, Instrument};

/// Global connection counter for tracking active connections.
static CONNECTION_COUNT: AtomicUsize = AtomicUsize::new(0);

// ═══════════════════════════════════════════════════════════════════════════
// Connection Handling
// ═══════════════════════════════════════════════════════════════════════════

/// Handles a single TCP connection. Reads lines and echoes them back.
///
/// This function uses BufReader for efficient line-oriented I/O.
/// Errors are handled per-connection: one bad client won't crash the server.
async fn handle_connection(
    mut stream: TcpStream,
    peer: std::net::SocketAddr,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<()> {
    // Increment connection counter.
    let prev = CONNECTION_COUNT.fetch_add(1, Ordering::Relaxed);
    info!(peer = %peer, active = prev + 1, "New connection established");

    // Set a span for this connection's logs.
    let span = info_span!("connection", peer = %peer);

    async {
        // Split the stream into reader and writer halves.
        // This allows concurrent read and write operations.
        let (reader, mut writer) = stream.split();

        // BufReader provides line-based reading without manual buffering.
        let mut buf_reader = BufReader::new(reader);
        let mut line = String::new();

        loop {
            // Wait for either a new line OR a shutdown signal.
            tokio::select! {
                read_result = buf_reader.read_line(&mut line) => {
                    match read_result {
                        Ok(0) => {
                            // 0 bytes = EOF = client closed connection.
                            info!("Client disconnected");
                            break;
                        }
                        Ok(_) => {
                            // Got a line (includes trailing newline).
                            let trimmed = line.trim();
                            info!(bytes = line.len(), "Received");

                            // Echo back with acknowledgment prefix.
                            let response = format!("Echo: {}\n", trimmed);
                            if let Err(e) = writer.write_all(response.as_bytes()).await {
                                warn!("Failed to write to client: {e}");
                                break;
                            }
                            if let Err(e) = writer.flush().await {
                                warn!("Failed to flush: {e}");
                                break;
                            }

                            line.clear();
                        }
                        Err(e) => {
                            // Read error. Don't crash - just log and disconnect.
                            warn!("Read error: {e}. Disconnecting client.");
                            break;
                        }
                    }
                }
                _ = shutdown_rx.changed() => {
                    info!("Shutdown signal received, closing connection");
                    let _ = writer.shutdown().await;
                    break;
                }
            }
        }

        // Decrement connection counter.
        let remaining = CONNECTION_COUNT.fetch_sub(1, Ordering::Relaxed) - 1;
        info!(active = remaining, "Connection closed");
    }
    .instrument(span)
    .await;

    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════
// Server with Graceful Shutdown
// ═══════════════════════════════════════════════════════════════════════════

/// Runs the TCP echo server with graceful shutdown.
async fn run_server(addr: &str) -> Result<()> {
    let listener = TcpListener::bind(addr).await?;
    info!("TCP echo server listening on {addr}");
    info!("Press Ctrl+C to stop the server.");

    // Create a watch channel for shutdown signaling.
    // When a shutdown is triggered, all tasks see the change.
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    // Clone the receiver for spawning into tasks.
    let mut shutdown_rx_main = shutdown_rx.clone();

    // ── Graceful Shutdown with Ctrl+C ──
    // Spawn a task to wait for the SIGINT (Ctrl+C) signal.
    let shutdown_handle = tokio::spawn(async move {
        // tokio::signal::ctrl_c() waits for SIGINT.
        match tokio::signal::ctrl_c().await {
            Ok(()) => {
                info!("Ctrl+C received! Shutting down gracefully...");
                // Signal all tasks to shut down.
                let _ = shutdown_tx.send(true);
            }
            Err(e) => {
                error!("Failed to listen for Ctrl+C: {e}");
            }
        }
    });

    // ── Main Accept Loop ──
    loop {
        // Accept with a short timeout so we can check for shutdown.
        tokio::select! {
            accept_result = listener.accept() => {
                match accept_result {
                    Ok((stream, peer)) => {
                        // Spawn a new task for each connection.
                        // This allows handling many connections concurrently.
                        // Each task has its own error handling - one bad client
                        // won't affect others.
                        let rx = shutdown_rx_main.clone();
                        tokio::spawn(async move {
                            if let Err(e) = handle_connection(stream, peer, rx).await {
                                warn!(%peer, error = %e, "Connection handler error");
                            }
                        });
                    }
                    Err(e) => {
                        error!("Accept error: {e}");
                        // Continue accepting despite errors.
                        tokio::time::sleep(Duration::from_millis(100)).await;
                    }
                }
            }
            _ = shutdown_rx_main.changed() => {
                info!("Accept loop shutting down...");
                break;
            }
        }
    }

    // Wait for the shutdown handler to complete.
    let _ = shutdown_handle.await;

    info!("Server shut down gracefully.");
    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════
// Simple Echo Client for Testing
// ═══════════════════════════════════════════════════════════════════════════

/// A simple client that connects, sends a message, and prints the echo.
async fn run_client(server_addr: &str, message: &str) -> Result<()> {
    info!("Connecting to server at {server_addr}...");

    let mut stream = TcpStream::connect(server_addr).await?;
    info!("Connected!");

    let (reader, mut writer) = stream.split();
    let mut buf_reader = BufReader::new(reader);

    // Send message
    let full_msg = format!("{message}\n");
    writer.write_all(full_msg.as_bytes()).await?;
    writer.flush().await?;
    info!("Sent: {message}");

    // Read echo
    let mut response = String::new();
    buf_reader.read_line(&mut response).await?;
    info!("Received: {}", response.trim());

    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════
// MAIN
// ═══════════════════════════════════════════════════════════════════════════

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing subscriber with structured logging.
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .with_target(false)
        .compact()
        .init();

    println!("═══ TCP Echo Server with Tokio ═══");
    println!("This server demonstrates graceful shutdown, connection tracking,");
    println!("per-connection error isolation, and structured logging.");
    println!();

    // Parse command line for mode: server or client.
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("server");

    match mode {
        "server" => {
            let addr = args.get(2).map(|s| s.as_str()).unwrap_or("127.0.0.1:12345");
            run_server(addr).await?;
        }
        "client" => {
            let addr = args.get(2).map(|s| s.as_str()).unwrap_or("127.0.0.1:12345");
            let msg = args.get(3).map(|s| s.as_str()).unwrap_or("Hello, TCP server!");
            run_client(addr, msg).await?;
        }
        other => {
            eprintln!("Unknown mode: {other}. Use 'server' or 'client'.");
            eprintln!();
            eprintln!("  Server: cargo run -p advanced-tcp-server -- server [addr]");
            eprintln!("  Client: cargo run -p advanced-tcp-server -- client [addr] [message]");
        }
    }

    Ok(())
}
