# Advanced Rust: Systems & Async Programming

> *"Where Rust truly shines — building concurrent, networked, and high-performance systems."*

## Overview

This section covers the advanced topics that make Rust unique for systems programming: async/await, concurrency, networking, memory management, and metaprogramming. By the end, you'll be building production-grade networked and concurrent systems.

## Modules

| Module | What You'll Learn |
|--------|------------------|
| **async_tokio** | async/await, Tokio runtime, tasks, select!, join!, cancellation |
| **threading** | std::thread, scoped threads, Send/Sync, thread locals |
| **channels** | std::mpsc, crossbeam, tokio channels, patterns, backpressure |
| **arc_mutex** | Arc<Mutex<T>>, RwLock, parking_lot, DashMap, deadlock prevention |
| **atomics** | AtomicBool/Usize, orderings, CAS, memory barriers, lock-free |
| **networking** | TcpListener/Stream, UdpSocket, DNS, non-blocking I/O |
| **tcp_server** | Production TCP server: graceful shutdown, connection limits, logging |
| **websocket** | WebSocket server with tokio-tungstenite, broadcast, ping/pong |
| **web_server** | Axum REST API: routing, state, extractors, middleware, error handling |
| **serialization** | Serde: derive, custom impl, attributes, versioning, JSON |
| **database** | SQLite with SQLx: migrations, queries, connection pool |
| **memory_management** | Custom allocators, arenas, memory maps, layout |
| **pinning** | Pin<P>, self-referential types, pin projection, async pinning |
| **async_traits** | async fn in traits, RPITIT, dyn dispatch with async |
| **proc_macros** | Derive, attribute, function-like macros, TokenStream |
| **exercises** | Hands-on advanced practice |

## Learning Path

1. **Async Tokio** — the foundation for all async Rust
2. **Threading + Channels + Arc/Mutex** — concurrency toolkit (study together)
3. **Atomics** — lock-free programming
4. **Networking + TCP Server** — network I/O (study together)
5. **WebSocket + Web Server** — application protocols
6. **Serialization + Database** — data layer
7. **Memory Management + Pinning** — systems programming depth
8. **Async Traits + Proc Macros** — advanced abstraction

## Running Modules

```bash
cargo run -p advanced-async-tokio
cargo run -p advanced-tcp-server
cargo run -p advanced-web-server
cargo test -p advanced-exercises
```

## Key Takeaways

By the end of this section, you should:
- Write async Rust fluently with Tokio
- Build concurrent systems safely
- Create TCP/UDP servers and clients
- Build REST APIs with Axum
- Understand pinning and why it exists
- Write serialization schemas with Serde
- Use databases asynchronously
- Understand memory model implications

## Prerequisites

Complete **beginner/** and **intermediate/** before starting this section.

## Keywords

advanced, async, tokio, await, concurrency, threads, channels, arc, mutex, atomics, lock-free, networking, tcp, websocket, axum, REST API, serde, serialization, database, sqlx, memory, pinning, pin, async traits, proc macros, systems programming

## Next Steps

After mastering the advanced modules, build the **projects/** to apply everything you've learned.
