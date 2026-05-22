// ============================================================================
// Rust Networking: TCP, UDP, DNS Resolution with Tokio
// ============================================================================
//
// This module demonstrates core networking primitives using Tokio's async I/O.
// All operations are non-blocking and driven by the Tokio reactor.
//
// Network Stack (simplified):
//
//   ┌─────────────────────────────┐
//   │       Application           │  ← HTTP, WebSocket, custom protocols
//   ├─────────────────────────────┤
//   │       TCP / UDP             │  ← Transport layer (our focus here)
//   ├─────────────────────────────┤
//   │       IP (IPv4 / IPv6)      │  ← Network layer
//   ├─────────────────────────────┤
//   │       Ethernet / WiFi       │  ← Link layer
//   └─────────────────────────────┘

use std::net::ToSocketAddrs;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::time::timeout;

// ═══════════════════════════════════════════════════════════════════════════
// 1. TCP Server: Bind, Accept, Read/Write
// ═══════════════════════════════════════════════════════════════════════════
//
// A TCP server:
//   1. Binds to an address (IP + port)
//   2. Listens for incoming connections (accept loop)
//   3. For each connection, spawns a task to handle it
//   4. Reads data, processes it, writes back

/// Starts a simple TCP echo server on the given address.
/// Each connection is handled by reading lines and echoing them back.
async fn run_tcp_server(addr: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Bind to the address. This creates the listening socket.
    let listener = TcpListener::bind(addr).await?;
    println!("  TCP server listening on {addr}");

    // Accept loop: handles connections one at a time.
    // In a real server, you'd spawn each connection.
    loop {
        // Accept a new connection.
        // This .await yields until a client connects.
        let (stream, peer) = match timeout(Duration::from_secs(2), listener.accept()).await {
            Ok(Ok(conn)) => conn,
            Ok(Err(e)) => {
                eprintln!("  Accept error: {e}");
                continue;
            }
            Err(_) => {
                // Timeout - exit the accept loop for demo purposes.
                println!("  Server timeout reached, stopping.");
                break;
            }
        };

        println!("  Accepted connection from: {peer}");

        // Handle this connection.
        // For simplicity, we handle it in the main task.
        // In practice: tokio::spawn(handle_connection(stream));
        if let Err(e) = handle_tcp_connection(stream).await {
            eprintln!("  Connection error: {e}");
        }
    }

    Ok(())
}

/// Handles a single TCP connection: reads data and echoes it back.
async fn handle_tcp_connection(mut stream: TcpStream) -> Result<(), Box<dyn std::error::Error>> {
    // Create a buffered reader for line-oriented reading.
    let (reader, mut writer) = stream.split();

    let mut buf_reader = BufReader::new(reader);
    let mut line = String::new();

    // Read lines until EOF.
    loop {
        line.clear();
        let bytes_read = buf_reader.read_line(&mut line).await?;

        if bytes_read == 0 {
            // EOF: client closed the connection.
            println!("  Client disconnected");
            break;
        }

        // Echo back the received line.
        writer.write_all(line.as_bytes()).await?;
        writer.flush().await?;
    }

    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════
// 2. TCP Client: Connect and Send/Receive
// ═══════════════════════════════════════════════════════════════════════════

/// Connects to a TCP server, sends a message, and receives the echo.
async fn tcp_client(server_addr: &str, message: &str) -> Result<String, Box<dyn std::error::Error>> {
    // Connect to the server with a timeout.
    let mut stream = timeout(Duration::from_secs(5), TcpStream::connect(server_addr)).await??;
    println!("  Connected to {server_addr}");

    let (reader, mut writer) = stream.split();

    // Send the message (add newline for the line-based protocol).
    let full_msg = format!("{message}\n");
    writer.write_all(full_msg.as_bytes()).await?;
    writer.flush().await?;
    println!("  Sent: {message}");

    // Shut down the write side to signal EOF.
    // The server will see bytes_read == 0 and close.
    // For echo, we keep it open and just read the response.
    // Actually, let's use shutdown() properly:
    // writer.shutdown() is not available on split writer.
    // We'll use a different approach: read until newline.

    // Read the echoed response.
    let mut buf_reader = BufReader::new(reader);
    let mut response = String::new();
    buf_reader.read_line(&mut response).await?;

    let response = response.trim().to_string();
    println!("  Received: {response}");

    Ok(response)
}

// ═══════════════════════════════════════════════════════════════════════════
// 3. Handling Multiple Connections Concurrently
// ═══════════════════════════════════════════════════════════════════════════
//
// In a real server, you'd spawn a new task for each connection.
// This allows handling thousands of connections concurrently.

async fn run_concurrent_server(addr: &str) -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind(addr).await?;
    println!("  Concurrent TCP server on {addr}");
    println!("  Spawning a new task per connection...");

    // Accept connections with a limit for the demo.
    for _ in 0..3 {
        let (stream, peer) = listener.accept().await?;
        println!("  Spawning handler for {peer}");

        // Spawn a NEW TASK for each connection.
        // This is what makes async servers scalable.
        tokio::spawn(async move {
            if let Err(e) = handle_tcp_connection(stream).await {
                eprintln!("  Handler error for {peer}: {e}");
            }
        });
    }

    println!("  Concurrent demo done.");
    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════
// 4. UDP Socket: Bind, Send, Receive
// ═══════════════════════════════════════════════════════════════════════════
//
// UDP is connectionless: no accept/connect, just send packets to addresses.
//   - Unreliable (packets may be lost or arrive out of order)
//   - Low overhead (no handshake, no connection state)
//   - Message-oriented (preserves packet boundaries)

async fn run_udp_echo(addr: &str) -> Result<(), Box<dyn std::error::Error>> {
    let socket = UdpSocket::bind(addr).await?;
    println!("  UDP socket listening on {addr}");

    let mut buf = [0u8; 1024];

    // Receive a single packet (for demo purposes).
    let (len, peer) = socket.recv_from(&mut buf).await?;
    let received = std::str::from_utf8(&buf[..len]).unwrap_or("<invalid utf8>");
    println!("  UDP received {len} bytes from {peer}: {received}");

    // Echo back to the same address.
    let sent = socket.send_to(&buf[..len], &peer).await?;
    println!("  UDP echoed {sent} bytes back to {peer}");

    Ok(())
}

/// Sends a UDP packet and waits for a response (echo client).
async fn udp_client(server_addr: &str, message: &str) -> Result<String, Box<dyn std::error::Error>> {
    // Bind to any local port (port 0 = OS picks one).
    let socket = UdpSocket::bind("0.0.0.0:0").await?;
    socket.connect(server_addr).await?; // Connect simplifies send/recv
    println!("  UDP client bound, connected to {server_addr}");

    // Send the message.
    socket.send(message.as_bytes()).await?;
    println!("  UDP sent: {message}");

    // Receive the echo.
    let mut buf = [0u8; 1024];
    let len = socket.recv(&mut buf).await?;
    let response = std::str::from_utf8(&buf[..len])
        .unwrap_or("<invalid utf8>")
        .trim()
        .to_string();
    println!("  UDP received: {response}");

    Ok(response)
}

// ═══════════════════════════════════════════════════════════════════════════
// 5. DNS Resolution with ToSocketAddrs
// ═══════════════════════════════════════════════════════════════════════════
//
// ToSocketAddrs is a trait that converts domain name strings into socket
// addresses. It performs DNS resolution.

fn demo_dns_resolution() {
    println!();
    println!("═══ DNS Resolution with ToSocketAddrs ═══");

    // ToSocketAddrs resolves a host:port string to one or more SocketAddr.
    // This performs a DNS lookup synchronously (std, not tokio).
    let host = "localhost:8080";
    println!("  Resolving: {host}");

    match host.to_socket_addrs() {
        Ok(addrs) => {
            let addrs: Vec<_> = addrs.collect();
            println!("  Resolved to: {addrs:?}");
            println!("  (localhost typically resolves to 127.0.0.1 and/or [::1])");
        }
        Err(e) => {
            eprintln!("  DNS resolution failed: {e}");
        }
    }

    // Multiple addresses for a real domain.
    let domain = "example.com:80";
    println!("  Resolving: {domain}");
    match domain.to_socket_addrs() {
        Ok(addrs) => {
            let addrs: Vec<_> = addrs.collect();
            println!("  Resolved to: {addrs:?}");
            println!("  (A domain can resolve to multiple IPs for load balancing)");
        }
        Err(e) => {
            eprintln!("  DNS resolution failed: {e}");
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// 6. Connection Timeout
// ═══════════════════════════════════════════════════════════════════════════

async fn demo_connection_timeout() {
    println!();
    println!("═══ Connection Timeout ═══");

    // Attempt to connect to a non-routable address (will time out).
    // Using tokio::time::timeout to limit how long we wait.
    let result = timeout(
        Duration::from_secs(3),
        TcpStream::connect("10.255.255.1:12345"),
    )
    .await;

    match result {
        Ok(Ok(_stream)) => {
            println!("  Connected (unexpected)");
        }
        Ok(Err(e)) => {
            println!("  Connection failed: {e}");
        }
        Err(_elapsed) => {
            println!("  Connection timed out after 3 seconds (expected)");
        }
    }

    println!("  Pattern: Wrap TcpStream::connect() in time::timeout()");
    println!("  This prevents the application from hanging on slow networks.");
}

// ═══════════════════════════════════════════════════════════════════════════
// MAIN: Run Demonstrations
// ═══════════════════════════════════════════════════════════════════════════

#[tokio::main]
async fn main() {
    println!("═══ Rust Networking with Tokio ═══");
    println!("This module demonstrates TCP, UDP, and DNS resolution.");
    println!();

    // ── TCP Client-Server ──
    println!("═══ TCP Echo Server & Client ═══");

    // Start TCP server in the background.
    let server_handle = tokio::spawn(async {
        if let Err(e) = run_tcp_server("127.0.0.1:23456").await {
            eprintln!("TCP server error: {e}");
        }
    });

    // Give the server a moment to start.
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Connect a client to the echo server.
    match tcp_client("127.0.0.1:23456", "Hello, TCP!").await {
        Ok(response) => println!("  Echo response: {response}"),
        Err(e) => eprintln!("  TCP client error: {e}"),
    }

    // Wait for server to finish.
    let _ = server_handle.await;

    // ── Concurrent Server ──
    println!();
    println!("═══ Concurrent Connections ═══");
    let conc_handle = tokio::spawn(async {
        if let Err(e) = run_concurrent_server("127.0.0.1:23457").await {
            eprintln!("Concurrent server error: {e}");
        }
    });

    tokio::time::sleep(Duration::from_millis(100)).await;

    // Connect a few clients simultaneously.
    let client1 = tokio::spawn(async {
        let _ = tcp_client("127.0.0.1:23457", "Client 1").await;
    });
    let client2 = tokio::spawn(async {
        let _ = tcp_client("127.0.0.1:23457", "Client 2").await;
    });
    let _ = tokio::join!(client1, client2);
    let _ = conc_handle.await;

    // ── UDP ──
    println!();
    println!("═══ UDP Echo ═══");

    // Run the UDP server briefly, then send a packet.
    let udp_handle = tokio::spawn(async {
        if let Err(e) = run_udp_echo("127.0.0.1:23458").await {
            eprintln!("UDP server error: {e}");
        }
    });

    tokio::time::sleep(Duration::from_millis(100)).await;

    match udp_client("127.0.0.1:23458", "Hello, UDP!").await {
        Ok(response) => println!("  UDP echo response: {response}"),
        Err(e) => eprintln!("  UDP client error: {e}"),
    }

    let _ = udp_handle.await;

    // ── DNS Resolution ──
    demo_dns_resolution();

    // ── Timeout ──
    demo_connection_timeout().await;

    println!();
    println!("═══ Summary ═══");
    println!("✓ TcpListener::bind() + accept() for servers");
    println!("✓ TcpStream::connect() for clients");
    println!("✓ Async read/write with BufReader and lines");
    println!("✓ tokio::spawn per connection for concurrency");
    println!("✓ UdpSocket::bind() + send_to()/recv_from()");
    println!("✓ DNS resolution with ToSocketAddrs");
    println!("✓ Connection timeout with tokio::time::timeout");
}
