# WebSocket Chat Server

A real-time WebSocket chat server built with `tokio-tungstenite` and Axum, supporting multiple chat rooms, message broadcasting, and concurrent WebSocket connections. This project teaches bidirectional, persistent communication between clients and servers.

## Overview

This project extends the TCP chat concept into the WebSocket protocol, providing true bidirectional communication over a single connection. It integrates with the Axum web framework to serve both HTTP and WebSocket endpoints from the same server, making it suitable for production web applications. The server supports multiple named chat rooms, user join/leave notifications, and efficient message broadcasting to all room participants.

## Architecture

```
src/
├── main.rs      — Axum server setup, WebSocket upgrade handler, room management, broadcast
```

**Planned module structure** (as the project requires implementation):
- `room.rs` — ChatRoom struct with connected clients and broadcast logic
- `session.rs` — Per-connection WebSocket session management
- `handlers.rs` — Axum route handlers for WebSocket upgrade
- `types.rs` — Shared message types and connection metadata

**Message Flow**:
1. Client connects via HTTP, requests WebSocket upgrade (`Upgrade: websocket`)
2. Axum handler upgrades the connection to a WebSocket
3. Session task spawns: reads messages from the WebSocket, forwards to room broadcaster
4. Room broadcaster receives messages, fans out to all connected sessions in the room
5. Each session's write task pushes formatted messages to its WebSocket stream

**Room Architecture**: A `HashMap<String, Room>` maps room names to their state. Each `Room` contains a `HashMap<String, UnboundedSender<Message>>` tracking connected users. Rooms are created on-demand when the first user joins. When the last user leaves, the room is cleaned up.

## How to Run

```bash
# Start the WebSocket server
cargo run -p websocket-chat

# Server starts on http://127.0.0.1:3000
# WebSocket endpoint at ws://127.0.0.1:3000/ws
```

### Testing with a WebSocket Client

Using `websocat` or a browser console:
```bash
# Connect to the chat server
websocat ws://127.0.0.1:3000/ws?room=lobby&nickname=Alice

# In another terminal
websocat ws://127.0.0.1:3000/ws?room=lobby&nickname=Bob
```

## API Documentation

### WebSocket Endpoint

```
ws://<host>:<port>/ws?room=<room_name>&nickname=<nickname>
```

| Query Param | Type     | Required | Description                |
|-------------|----------|----------|----------------------------|
| `room`      | `String` | Yes      | Chat room name to join     |
| `nickname`  | `String` | Yes      | Display name in the room   |

### Message Format

All messages are JSON-encoded:

```json
// Client -> Server
{ "type": "message", "content": "Hello everyone!" }

// Server -> Client (chat message)
{ "type": "chat", "from": "Alice", "content": "Hello everyone!", "timestamp": "2026-05-22T10:00:00Z" }

// Server -> Client (system message)
{ "type": "system", "content": "Alice joined the room" }

// Server -> Client (error)
{ "type": "error", "content": "Nickname already taken in this room" }
```

### Client Commands

| Command               | Description                       |
|-----------------------|-----------------------------------|
| `/join <room>`        | Switch to a different room        |
| `/leave`              | Leave the current room            |
| `/list`               | List users in the current room    |
| `/nick <name>`        | Change nickname                   |
| `/help`               | Show available commands           |
| `/quit`               | Disconnect from the server        |

## File Structure

```
websocket_chat/
├── Cargo.toml    — Axum, tokio, tokio-tungstenite, futures-util, serde, uuid
└── src/
    └── main.rs   — Server setup, WebSocket handler, room management, broadcast logic
```

## Key Rust Concepts Demonstrated

- **WebSocket Protocol**: HTTP upgrade handshake, frame-based bidirectional communication
- **Axum + WebSocket Integration**: Using Axum's `WebSocketUpgrade` extractor for seamless WS support
- **Tokio-tungstenite**: Async WebSocket implementation for the Tokio ecosystem
- **Stream-based I/O**: Using `futures-util::StreamExt` and `SinkExt` for WebSocket message streams
- **Room-based State Management**: Thread-safe room tracking with `Arc<DashMap<String, Room>>`
- **Broadcast Pattern**: Fan-out message distribution to all room participants
- **Connection Lifecycle**: Clean WebSocket close handling, room cleanup on disconnect
- **JSON Message Serialization**: Typed message enums serialized to/from JSON
- **Concurrent Connection Handling**: Each WebSocket connection runs in its own spawned task
- **Graceful Shutdown**: Signal handling for clean server shutdown

## Learning Outcomes

After completing this project, you will be able to:
- Implement WebSocket servers with `tokio-tungstenite` and Axum
- Handle HTTP-to-WebSocket upgrade handshakes
- Manage multiple chat rooms with dynamic creation/cleanup
- Implement bidirectional streaming with `Stream` and `Sink` traits
- Broadcast messages efficiently to multiple connected clients
- Handle WebSocket close frames and connection drops
- Parse and generate structured JSON messages
- Integrate WebSocket endpoints with a REST API server

## Extension Ideas

- Add typing indicators broadcast while a user is typing
- Implement message history with last 50 messages per room
- Add file/image sharing over WebSocket with binary frames
- Implement private whisper messages between users
- Add emoji rendering and custom formatting
- Store chat history in a database for persistence
- Add rate limiting per connection
- Implement multi-server room synchronization with Redis pub/sub
- Add a web client with HTML/CSS/JavaScript in a `static/` directory

## Troubleshooting

| Problem                          | Solution                                               |
|----------------------------------|--------------------------------------------------------|
| WebSocket connection fails       | Check the URL scheme (`ws://` not `http://`)           |
| Connection closed immediately    | Verify `room` and `nickname` query params are provided |
| Messages not received            | Check JSON format matches the expected schema          |
| Port conflict                    | Change the port in server configuration                |
| Browser CORS issues              | Add CORS middleware via tower-http                     |
| High memory usage with many clients | Use bounded channels and implement backpressure     |

## Keywords

WebSocket, tokio-tungstenite, Axum, real-time, bidirectional, chat room, broadcast, streaming, futures-util, upgrade handshake, persistent connection, pub-sub, event-driven, JSON messages, concurrent connections

## Related Modules

Complete these before starting this project:
- **advanced/websocket** — WebSocket protocol fundamentals
- **advanced/async_tokio** — Async runtime and task spawning
- **advanced/web_server** — HTTP server architecture with Axum
- **advanced/async_traits** — Implementing `Stream` and `Sink` for custom types
- **projects/tcp_chat_server** — Chat server patterns (broadcast, rooms, nicknames)
- **projects/task_manager_api** — Axum middleware and state management
