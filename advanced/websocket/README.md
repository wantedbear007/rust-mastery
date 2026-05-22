# WebSocket Server with tokio-tungstenite

## Module Overview

This module covers WebSocket protocol implementation using `tokio-tungstenite`, the most popular WebSocket library in the Rust ecosystem. WebSocket provides full-duplex communication over a single TCP connection, enabling real-time applications like chat, live updates, gaming, and collaborative editing. You'll learn the WebSocket handshake, message framing, broadcast patterns, and backpressure.

## Theory

### The WebSocket Protocol

WebSocket starts as an HTTP request, then **upgrades** to a persistent, bidirectional protocol:

```
Client                              Server
  │                                    │
  │──── GET /chat HTTP/1.1 ───────────▶│  Standard HTTP request
  │    Upgrade: websocket              │  with upgrade headers
  │    Sec-WebSocket-Key: xxx          │
  │                                    │
  │◀─── HTTP/1.1 101 Switching ────────│  Server confirms upgrade
  │    Upgrade: websocket              │
  │    Sec-WebSocket-Accept: yyy       │
  │                                    │
  │═══════════ bidirectional ═════════▶│  Now WebSocket frames
  │  binary/text frames               │
```

After the upgrade, data is sent in **frames**:

- **Text frames** — UTF-8 encoded strings
- **Binary frames** — Raw bytes
- **Ping/Pong frames** — Keep-alive
- **Close frames** — Graceful disconnection

### Why WebSocket?

| Feature | HTTP | WebSocket |
|---------|------|-----------|
| Direction | Request-response | Bidirectional |
| Overhead | Headers per request | Minimal (2–14 bytes per frame) |
| Real-time | Polling/SSE needed | Push from server |
| Connection | Short-lived | Persistent |
| Protocol | Text | Text + Binary |

### Basic Server with tokio-tungstenite

```rust
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{accept_async, tungstenite::Message};
use futures_util::{SinkExt, StreamExt};

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:9001").await.unwrap();

    while let Ok((stream, addr)) = listener.accept().await {
        tokio::spawn(handle_connection(stream, addr));
    }
}

async fn handle_connection(stream: TcpStream, addr: std::net::SocketAddr) {
    let ws_stream = accept_async(stream).await.unwrap();
    let (mut write, mut read) = ws_stream.split();
    println!("New WebSocket connection: {addr}");

    while let Some(Ok(msg)) = read.next().await {
        match msg {
            Message::Text(text) => {
                println!("Received: {text}");
                write.send(Message::Text(format!("Echo: {text}"))).await.unwrap();
            }
            Message::Binary(data) => {
                println!("Received binary: {} bytes", data.len());
                write.send(Message::Binary(data)).await.unwrap();
            }
            Message::Ping(_) | Message::Pong(_) => {
                // tokio-tungstenite handles ping/pong automatically
            }
            Message::Close(_) => {
                println!("Client {addr} disconnected");
                break;
            }
        }
    }
}
```

### Broadcast Pattern

To send messages to all connected clients, share a broadcast channel:

```rust
use tokio::sync::broadcast;
use futures_util::{SinkExt, StreamExt};

#[tokio::main]
async fn main() {
    let (tx, _) = broadcast::channel::<String>(100);
    let listener = TcpListener::bind("127.0.0.1:9001").await.unwrap();

    loop {
        let (stream, addr) = listener.accept().await.unwrap();
        let tx = tx.clone();
        let mut rx = tx.subscribe();

        tokio::spawn(async move {
            let ws_stream = accept_async(stream).await.unwrap();
            let (mut write, mut read) = ws_stream.split();

            // Forward broadcast messages to this client
            let send_task = tokio::spawn(async move {
                while let Ok(msg) = rx.recv().await {
                    if write.send(Message::Text(msg)).await.is_err() {
                        break;
                    }
                }
            });

            // Forward this client's messages to broadcast
            while let Some(Ok(msg)) = read.next().await {
                if let Message::Text(text) = msg {
                    let _ = tx.send(text);
                }
            }

            send_task.abort();
        });
    }
}
```

### Ping/Pong and Keep-Alive

WebSocket has built-in keep-alive through Ping/Pong frames. The server sends a Ping, and the client must respond with a Pong (or be disconnected):

```rust
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio::time::{interval, Duration};

// In the connection handler
let mut ping_interval = interval(Duration::from_secs(10));

loop {
    tokio::select! {
        msg = read.next() => {
            match msg {
                Some(Ok(Message::Close(_))) | None => break,
                Some(Ok(msg)) => handle_message(msg),
                _ => {}
            }
        }
        _ = ping_interval.tick() => {
            write.send(Message::Ping(vec![])).await.unwrap();
        }
    }
}
```

## Common Mistakes

1. **Not handling the HTTP upgrade properly** — Must accept the upgrade before sending/receiving WebSocket frames.
2. **Blocking the event loop in message handlers** — If `handle_message` is slow, it delays all other messages.
3. **Not handling connection drops** — Network disconnections happen. Always handle `read.next()` returning `None`.
4. **Unbounded broadcast channels** — If a slow client causes the broadcast channel to fill up, use `try_send` or implement per-client backpressure.
5. **Sending from multiple tasks without splitting** — Always use `split()` to get separate read/write halves.

## Related Modules

- **tcp_server** — TCP server fundamentals
- **networking** — TCP protocol basics
- **web_server** — HTTP servers that often serve WebSocket on the same port
- **channels** — Broadcast channels for fan-out

## Learning Outcomes

- Set up a WebSocket server with tokio-tungstenite
- Handle the HTTP upgrade handshake
- Send and receive text and binary frames
- Implement broadcast/multi-client patterns
- Handle ping/pong keep-alive
- Apply backpressure to protect server memory

## Interview Questions

1. How does the WebSocket handshake work? Explain the HTTP upgrade.
2. What is the difference between WebSocket and Server-Sent Events (SSE)?
3. How do you handle thousands of concurrent WebSocket connections?
4. What is the purpose of WebSocket Ping/Pong frames?
5. How does WebSocket provide full-duplex communication over TCP?
6. What are the different WebSocket frame types?

## Keywords

`WebSocket`, `tokio-tungstenite`, `tungstenite`, `futures-util`, `SinkExt`, `StreamExt`, `accept_async`, `Message`, `Text`, `Binary`, `Ping`, `Pong`, `Close`, `upgrade`, `handshake`, `broadcast`, `full-duplex`, `real-time`, `chat`, `WebSocket frame`, `split`, `Sink`, `Stream`
