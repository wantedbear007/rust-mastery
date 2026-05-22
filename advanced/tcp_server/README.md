# TCP Server with Tokio

## Module Overview

This module builds a production-quality TCP server using Tokio. Beyond basic accept loops, you'll learn about connection framing, graceful shutdown, backpressure, and handling misbehaving clients. TCP servers form the foundation of most networked applications — HTTP servers, databases, message queues, and custom protocols all run atop TCP.

## Theory

### The TCP Lifecycle

A TCP server follows this lifecycle:

1. **Bind** — Associate a socket with an address and port
2. **Listen** — Mark the socket as passive (accepting connections)
3. **Accept** — Extract a connected socket from the accept queue
4. **Read/Write** — Exchange data with the client
5. **Close** — Shut down the connection gracefully

### Framing

TCP is a **stream protocol** — there are no message boundaries. A single `write()` of 100 bytes may arrive as two reads of 50 bytes each. To handle this, you need **framing** — a way to delimit messages.

Common framing strategies:

- **Length-prefixed** — Each message starts with a 4-byte length field
- **Delimiter-based** — Messages end with a specific byte (e.g., `\n` for line-based protocols)
- **Fixed-size** — Every message is exactly N bytes

```rust
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

// Length-prefixed framing
async fn read_frame(stream: &mut TcpStream) -> Result<Vec<u8>, std::io::Error> {
    // Read 4-byte length prefix
    let mut len_buf = [0u8; 4];
    stream.read_exact(&mut len_buf).await?;
    let len = u32::from_be_bytes(len_buf) as usize;

    // Read exactly len bytes
    let mut data = vec![0u8; len];
    stream.read_exact(&mut data).await?;
    Ok(data)
}

async fn write_frame(stream: &mut TcpStream, data: &[u8]) -> Result<(), std::io::Error> {
    // Write 4-byte length prefix
    let len = (data.len() as u32).to_be_bytes();
    stream.write_all(&len).await?;
    stream.write_all(data).await?;
    Ok(())
}
```

### Graceful Shutdown

A TCP connection should be shut down gracefully — not just dropped:

```rust
use tokio::net::TcpStream;
use std::io;

async fn handle_client(mut stream: TcpStream) -> io::Result<()> {
    // ... read/write data ...

    // Shutdown the write half, signal EOF to the client
    stream.shutdown().await?;
    Ok(())
}
```

Use `Ctrl+C` handlers for server-level graceful shutdown:

```rust
#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();

    tokio::select! {
        _ = serve(listener) => {},
        _ = tokio::signal::ctrl_c() => {
            println!("Shutting down gracefully...");
        },
    }
}
```

### Connection Backpressure

Without backpressure, a slow client can cause unbounded memory growth on the server. Solutions:

- **Per-connection write buffer limits** — If a client isn't reading, stop writing to its buffer
- **Read-side backpressure** — Don't read from the socket if downstream is overwhelmed
- **Connection timeouts** — Disconnect clients that are too slow

```rust
use tokio::time::{timeout, Duration};

async fn handle_with_timeout(stream: TcpStream) {
    match timeout(Duration::from_secs(30), handle_client(stream)).await {
        Ok(Ok(())) => println!("Client done"),
        Ok(Err(e)) => eprintln!("Client error: {e}"),
        Err(_) => println!("Client timed out"),
    }
}
```

### Handling Connection Errors

Not all connections succeed, and established connections can fail at any time. Rust's `Result` type forces you to handle this:

```rust
loop {
    match listener.accept().await {
        Ok((stream, addr)) => {
            println!("New connection from {addr}");
            tokio::spawn(handle_client(stream));
        }
        Err(e) => {
            // Accept errors are usually transient (e.g., too many open files)
            eprintln!("Accept error: {e}");
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}
```

### The bytes crate

When working with TCP, the `bytes` crate provides efficient buffer management to avoid copying:

```rust
use bytes::{BytesMut, BufMut};

let mut buf = BytesMut::with_capacity(1024);
buf.put(&b"hello"[..]);

// Read into the buffer without reallocating
stream.read_buf(&mut buf).await?;
```

## Common Mistakes

1. **Not reading exactly the right amount** — TCP can deliver partial data. Use `read_exact` for fixed-size chunks.
2. **Blocking the accept loop** — Spawn each connection handler as a task. Don't process connections sequentially.
3. **Silently ignoring errors** — Network errors are not exceptional; they are expected. Handle them.
4. **No timeout on connections** — A client that connects but never sends data holds resources indefinitely.
5. **Unbounded buffering** — Clients that send data faster than you can process will exhaust memory.

## Related Modules

- **networking** — Low-level TCP/UDP socket concepts
- **web_server** — HTTP server built on top of TCP
- **websocket** — WebSocket protocol that upgrades from HTTP
- **async_tokio** — Tokio runtime fundamentals

## Learning Outcomes

- Build a TCP server with Tokio that handles multiple concurrent clients
- Implement length-prefixed framing for message boundaries
- Handle graceful shutdown with signal handling
- Apply backpressure to slow clients
- Use the `bytes` crate for zero-copy buffer management

## Interview Questions

1. What is the difference between TCP and a message-oriented protocol?
2. Why can't you assume a single `read()` returns a complete message?
3. What is graceful shutdown in TCP and how do you implement it?
4. How do you handle the case where `accept()` returns an error?
5. What is the "slow consumer" problem and how do you mitigate it?
6. How does `read_exact` differ from `read`?

## Keywords

`TCP server`, `Tokio`, `TcpListener`, `TcpStream`, `framing`, `length-prefix`, `read_exact`, `write_all`, `graceful shutdown`, `backpressure`, `bytes`, `BytesMut`, `timeout`, `accept loop`, `connection handling`, `shutdown`, `signal handling`, `Ctrl+C`
