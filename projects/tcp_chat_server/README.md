# TCP Chat Server

A multi-threaded TCP chat server built with Tokio that supports real-time message broadcasting, nicknames, and concurrent client connections. This project teaches asynchronous networking in Rust using the Tokio runtime.

## Overview

This project implements a real-time chat server where multiple clients can connect via TCP, choose nicknames, and exchange messages. It demonstrates fundamental async Rust patterns including event loops, channel-based communication, task spawning, and shared mutable state with `Mutex`. The server uses a hub-and-spoke architecture where a central message processor receives all client messages and broadcasts them to every connected client.

## Architecture

```
src/
├── main.rs      — Entry point (placeholder for server initialization)
├── server.rs    — Server core: TcpListener accept loop, broadcast message processing
└── client.rs    — Per-client handler: nickname prompt, read/write loops
```

**Message Flow**: Client connects → server registers a pending client entry → `handle_client` prompts for nickname → client read loop captures lines → messages sent via `mpsc::UnboundedSender` to the server's message channel → server broadcast task forwards to all registered client channels → each client's write task pushes to its TCP stream.

**Server Architecture** (`server.rs`):
- `ServerState` holds a `HashMap<String, mpsc::UnboundedSender<String>>` mapping nicknames to their outbound channels
- A single broadcast task loops on `msg_rx.recv()`, formats each message with the sender's nickname, and iterates all registered clients to send the broadcast
- The accept loop spawns a new Tokio task per connection, each with its own read/write channels
- Shared state is protected by `Arc<Mutex<ServerState>>`

**Client Architecture** (`client.rs`):
- `Client` struct holds a nickname and an `mpsc::UnboundedSender<String>` for outbound messages
- `handle_client()` splits the TCP stream into reader and writer halves
- A spawned broadcast task reads from the client's receive channel and writes to the TCP writer
- The main task reads lines from the TCP reader and forwards them to the server's message channel
- Supports `/quit` command for clean disconnection

## How to Run

```bash
# Start the server
cargo run -p tcp-chat-server

# In another terminal, connect with netcat or telnet
nc localhost 8080
# Enter your nickname when prompted, then start chatting
```

The server binds to `127.0.0.1:8080` by default.

## API Documentation

### Server Protocol

The server communicates over plain TCP. The protocol is line-based:
- Server sends: `Welcome! Enter your nickname: \n`
- Client responds with their desired nickname followed by `\n`
- All subsequent client messages are broadcast as `[nickname] message\n`
- System messages (join/leave) are broadcast without the `[nickname]` prefix
- Client can type `/quit` to disconnect

### Key Types

| Type                 | Description                                      |
|----------------------|--------------------------------------------------|
| `ServerState`        | Shared state with `HashMap` of nickname→sender   |
| `Client`             | Client struct with nickname and write channel    |
| `handle_client()`    | Async function managing a single client lifecycle |

### Channels

| Channel           | Type                                    | Purpose                        |
|-------------------|-----------------------------------------|--------------------------------|
| `msg_tx` / `msg_rx` | `mpsc::UnboundedSender<(String, String)>` | Client messages to broadcaster |
| `client_tx` / `client_rx` | `mpsc::UnboundedSender<String>`     | Broadcast messages to a client |

## File Structure

```
tcp_chat_server/
├── Cargo.toml    — Tokio, bytes, tracing, anyhow dependencies
└── src/
    ├── main.rs   — Entry point (stub, to call server::run())
    ├── server.rs — TcpListener accept loop, broadcast task, shared state
    └── client.rs — Per-connection handler, nickname prompt, read/write loops
```

## Key Rust Concepts Demonstrated

- **Async/Await with Tokio**: Full async runtime with `tokio::main`, `tokio::spawn`, `TcpListener`, `TcpStream`
- **mpsc Channels**: Multi-producer, single-consumer channels for message passing between tasks
- **Arc<Mutex<T>>**: Shared mutable state accessed safely across concurrent tasks
- **Stream Splitting**: `stream.split()` into separate reader and writer halves
- **Async BufReader**: Line-based async I/O with `AsyncBufReadExt` and `BufReader`
- **Graceful Shutdown**: Clean connection teardown, task abort on disconnect
- **Tracing**: Structured logging with `info!`, `warn!`, `error!` macros
- **Error Propagation**: `anyhow::Result` for async functions
- **Task Lifecycle**: Spawning, communicating with, and aborting async tasks
- **Broadcast Pattern**: One-to-many message distribution via cloned channels

## Learning Outcomes

After completing this project, you will be able to:
- Build async TCP servers with Tokio's networking primitives
- Use `mpsc` channels for inter-task communication
- Protect shared state with `Arc<Mutex<T>>` in async contexts
- Implement connection lifecycle management (connect, nickname, disconnect)
- Split TCP streams for simultaneous read/write
- Spawn and manage concurrent async tasks
- Handle graceful client disconnections
- Use structured logging with the `tracing` crate

## Extension Ideas

- Add chat rooms/channels that clients can join with `/join <room>`
- Implement private messaging with `/msg <nickname> <message>`
- Add a persistent message history buffer per room
- Implement rate limiting to prevent spam
- Add nickname collision detection and rename requests
- Support IRC-style commands (`/nick`, `/list`, `/help`)
- Add TLS encryption with `tokio-rustls`
- Implement a web UI frontend connecting to the TCP server

## Troubleshooting

| Problem                              | Solution                                              |
|--------------------------------------|-------------------------------------------------------|
| `Address already in use`             | Wait for the port to be released or use a different port |
| Connection refused                   | Ensure the server is running before connecting        |
| Client disconnects unexpectedly      | Check for `tracing` logs showing error or disconnect  |
| Messages not appearing               | Both client and server must use newline-terminated lines |
| Workspace build errors               | Run `cargo build` from workspace root first           |
| Main fn is empty                     | Implement `main.rs` to call `server::run("127.0.0.1:8080").await` |

## Keywords

TCP, tokio, async, networking, chat server, mpsc, broadcast, Arc, Mutex, stream splitting, BufReader, event loop, concurrent connections, real-time messaging, graceful shutdown, tracing

## Related Modules

Complete these before starting this project:
- **advanced/async_tokio** — Async/await fundamentals and Tokio runtime
- **advanced/threading** — Concurrent execution models
- **advanced/channels** — mpsc and other channel types
- **advanced/arc_mutex** — Shared state patterns with Arc and Mutex
- **advanced/tcp_server** — TCP socket programming basics
- **advanced/networking** — Network protocols and I/O patterns
- **projects/cli_todo_app** — Project structure, error handling, and code organization
