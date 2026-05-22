# Networking in Rust

## Module Overview

This module covers low-level networking in Rust using both the standard library's blocking I/O and Tokio's async networking primitives. You'll learn TCP and UDP socket programming, DNS resolution, non-blocking I/O patterns, and how the operating system's networking stack interacts with Rust's type system.

## Theory

### TCP vs UDP

**TCP (Transmission Control Protocol)** — Connection-oriented, reliable, ordered delivery. Uses three-way handshake, acknowledgments, and retransmission. Good for HTTP, databases, and any application where data integrity matters.

**UDP (User Datagram Protocol)** — Connectionless, best-effort delivery. No handshake, no ordering guarantees, no retransmission. Good for real-time applications like gaming, VoIP, and DNS where latency matters more than reliability.

### Socket Programming in Rust

The standard library provides `TcpListener`, `TcpStream`, and `UdpSocket` in `std::net`:

```rust
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0; 1024];
    stream.read(&mut buffer).unwrap();
    let response = b"HTTP/1.1 200 OK\r\n\r\nHello!";
    stream.write_all(response).unwrap();
}

let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
for stream in listener.incoming() {
    match stream {
        Ok(stream) => { handle_client(stream); }
        Err(e) => eprintln!("Connection failed: {e}"),
    }
}
```

### Async Networking with Tokio

For handling many concurrent connections, use Tokio's async networking:

```rust
use tokio::net::{TcpListener, TcpStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

async fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0; 1024];
    let n = stream.read(&mut buffer).await.unwrap();
    let response = b"HTTP/1.1 200 OK\r\n\r\nHello!";
    stream.write_all(response).await.unwrap();
}

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();
    loop {
        let (stream, _) = listener.accept().await.unwrap();
        tokio::spawn(async move {
            handle_client(stream).await;
        });
    }
}
```

### UDP Sockets

UDP is connectionless, so there's no `accept` — you bind and then receive from any sender:

```rust
use tokio::net::UdpSocket;

#[tokio::main]
async fn main() {
    let sock = UdpSocket::bind("0.0.0.0:8080").await.unwrap();
    let mut buf = [0; 1024];
    loop {
        let (len, addr) = sock.recv_from(&mut buf).await.unwrap();
        println!("Received {len} bytes from {addr}");
        sock.send_to(&buf[..len], &addr).await.unwrap();
    }
}
```

### DNS Resolution

Rust can resolve hostnames to IP addresses:

```rust
use std::net::ToSocketAddrs;

// Blocking DNS resolution
let addr = "google.com:80".to_socket_addrs().unwrap().next().unwrap();
println!("Resolved to: {addr}");
```

### Non-Blocking I/O Under the Hood

Under `std::net`, the kernel blocks the thread until I/O completes. Under Tokio, socket fds are registered with the OS event notification system (`epoll`, `kqueue`, `IOCP`). Instead of blocking, Tokio tasks yield and the reactor polls for readiness. When the fd is ready, the reactor wakes the task.

```
┌────────────────┐
│   Application  │  tasks yield at .await
├────────────────┤
│   Tokio Executor│  schedules tasks
├────────────────┤
│   I/O Reactor  │  polls epoll/kqueue
├────────────────┤
│   OS Kernel    │  manages TCP, UDP, sockets
└────────────────┘
```

## Common Mistakes

1. **Blocking the event loop** — If you do CPU-heavy work or synchronous I/O in an async context, you block all other tasks on that thread.
2. **Not handling partial reads** — TCP is a stream, not a message protocol. A single `read()` call may not return a complete message. Use framing (length-prefix or delimiter).
3. **Ignoring connection errors** — Network errors happen. Always handle `Result` types from networking calls.
4. **Assuming data arrives in one packet** — UDP can fragment. Your application must handle reassembly if needed.
5. **Binding to the wrong address** — `127.0.0.1` binds only to localhost. Use `0.0.0.0` to accept connections from all interfaces.

## Related Modules

- **tcp_server** — Full TCP server with framing and graceful shutdown
- **web_server** — HTTP-level server with Axum
- **websocket** — WebSocket protocol on top of TCP
- **async_tokio** — Async runtime that powers async networking

## Learning Outcomes

- Create TCP listeners and streams (sync and async)
- Write UDP senders and receivers
- Handle multiple concurrent connections efficiently
- Understand the OS-level networking model (sockets, file descriptors)
- Resolve DNS addresses programmatically
- Choose between TCP and UDP for different use cases

## Interview Questions

1. What is the difference between TCP and UDP? When would you use each?
2. How does Tokio achieve non-blocking I/O under the hood?
3. What is the "C10K problem" and how does async networking address it?
4. How do you handle partial TCP reads?
5. What does `TcpListener::bind("0.0.0.0:8080")` mean vs `127.0.0.1:8080`?
6. How does `epoll`/`kqueue` compare to a thread-per-connection model?

## Keywords

`TCP`, `UDP`, `TcpListener`, `TcpStream`, `UdpSocket`, `socket`, `epoll`, `kqueue`, `IOCP`, `DNS`, `non-blocking I/O`, `async networking`, `recv_from`, `send_to`, `ToSocketAddrs`, `connection handling`, `C10K`, `tokio::net`
