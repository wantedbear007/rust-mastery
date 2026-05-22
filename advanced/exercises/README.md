# Advanced Exercises

## Module Overview

This module contains a collection of advanced Rust exercises covering all the topics in this workshop. Each exercise is designed to reinforce specific concepts from the other modules — threading, async, memory management, serialization, and more. The exercises range from focused single-concept problems to larger multi-file projects.

## Exercise List

### Exercise 1: Thread-Safe Counter (Arc + Mutex + Atomics)

Build a concurrent counter that can be safely incremented from multiple threads. Implement three versions:

1. Using `Arc<Mutex<u64>>` — simple, safe, works for any type
2. Using `AtomicU64` — lock-free, faster for single integers
3. Using `fetch_add` with relaxed ordering — fastest but least safe

Compare the performance of each version with 10 threads and 1,000,000 increments per thread.

**Key Concepts**: `Arc`, `Mutex`, `AtomicU64`, `Ordering`, thread spawning, `join()`

### Exercise 2: MPMC Channel Implementation (Channels)

Implement a multi-producer, multi-consumer channel from scratch using `std::collections::VecDeque`, `Arc`, and `Mutex`. The channel should support:

- `send(value)` — non-blocking, returns error if all receivers are dropped
- `recv()` — blocking, waits until a value is available
- `try_recv()` — non-blocking, returns `None` if no value available
- Multiple senders and receivers via `clone()`

**Key Concepts**: internal mutability, `Mutex`, `Condvar`, channel semantics, `Drop` tracking

### Exercise 3: Async Web Scraper (Async Tokio + Networking)

Write an async web scraper that fetches multiple URLs concurrently using Tokio. Requirements:

- Accept a list of URLs from stdin or command-line arguments
- Fetch each URL concurrently using `reqwest` or raw TCP
- Apply a timeout to each request (5 seconds)
- Handle connection errors gracefully
- Output results as they complete (not all at once)

Bonus: Add a rate limiter that limits to N requests per second.

**Key Concepts**: `tokio::spawn`, `join_all`, `timeout`, `select!`, concurrent HTTP requests

### Exercise 4: Custom Serializer (Serialization)

Implement a custom binary serializer that can encode and decode a set of primitive types without using Serde. Your format should support:

- `u8`, `u16`, `u32`, `u64`, `i8`, `i16`, `i32`, `i64`
- `f32`, `f64`
- `bool`
- `String` (length-prefixed)
- `Vec<T>` (length-prefixed)

Then, write a derive-like macro (using `syn`/`quote`) that auto-generates the serialization/deserialization code for structs composed of these primitives.

**Key Concepts**: binary encoding, `Read`/`Write` traits, type mapping, code generation

### Exercise 5: Connection Pool (Arc + Mutex + Networking)

Build a generic connection pool that manages a set of reusable database connections. The pool should:

- Maintain a bounded set of connections
- Provide `acquire()` that blocks until a connection is available
- Provide `release(conn)` that returns the connection to the pool
- Handle poisoned/broken connections by discarding them
- Timeout when waiting for a connection

**Key Concepts**: `Arc<Mutex<T>>`, `Condvar`, generics, connection lifecycle, bounded queues

### Exercise 6: Mini HTTP Server (Web Server + TCP)

Build a minimal HTTP/1.1 server from scratch using only `TcpListener` (no Axum). Your server should:

- Parse HTTP request lines (method, path, version)
- Support `GET` and `POST` methods
- Serve static files from a `./public` directory
- Handle concurrent connections with a thread pool or async tasks
- Return proper status codes (200, 404, 405, 500)

**Key Concepts**: TCP sockets, HTTP protocol parsing, thread pool, async, file I/O

### Exercise 7: Lock-Free Stack (Atomics + Pinning)

Implement a Treiber stack — a lock-free, singly-linked stack using atomic pointers. This exercise requires understanding:

- `AtomicPtr` for lock-free node management
- Compare-and-swap (CAS) loops
- The ABA problem and how to mitigate it (hazard pointers or tagged pointers)
- Memory reclamation (when is it safe to free a node?)

**Key Concepts**: `AtomicPtr`, CAS, `compare_exchange`, ABA problem, lock-free data structures, memory ordering

### Exercise 8: Async Trait Handler (Async Traits)

Design a plugin system using async traits:

```rust
#[async_trait]
trait Middleware: Send + Sync {
    async fn before(&self, req: &mut Request) -> Result<()>;
    async fn after(&self, req: &Request, res: &mut Response) -> Result<()>;
}
```

Implement three middleware plugins:
1. Logger — logs request/response details
2. Auth — validates JWT tokens from headers
3. RateLimiter — per-IP rate limiting

Then combine them into a middleware chain.

**Key Concepts**: `#[async_trait]`, trait objects, `Send + Sync`, dynamic dispatch, middleware pattern

### Exercise 9: Schema Migration Tool (Database + Serialization)

Build a schema migration tool that:

- Reads migration files from a directory (numbered SQL files)
- Tracks applied migrations in a database table
- Applies pending migrations in order
- Rolls back on failure
- Supports both SQLite and PostgreSQL

**Key Concepts**: `sqlx`, file I/O, state tracking, transaction safety, atomic upgrades

### Exercise 10: Arena Allocator (Memory Management)

Implement a bump allocator (arena) that:

- Allocates memory from a pre-allocated block
- Supports allocation of any `Sized` type
- Frees all memory when the arena is dropped (no individual frees)
- Is safe to use (no dangling references)
- Uses `NonNull` and `Layout` for memory management

**Key Concepts**: custom allocator, unsafe code, `NonNull`, `Layout`, lifetime management, zero-overhead allocation

## How to Run Exercises

Each exercise should be implemented as a separate binary or test. The workspace is configured to support per-exercise compilation:

```bash
# Run a specific exercise (when implemented)
cargo run -p advanced-exercises --example exercise_1

# Run all exercise tests
cargo test -p advanced-exercises
```

## Learning Outcomes

- Combine concepts from multiple modules to solve real problems
- Write unsafe code safely (custom allocators, lock-free structures)
- Build practical tools (web scraper, HTTP server, connection pool)
- Implement wire protocols (binary serialization, HTTP)
- Design async systems with traits, middleware, and plugins

## Keywords

`exercises`, `practice problems`, `concurrent counter`, `MPMC channel`, `web scraper`, `binary serializer`, `connection pool`, `mini HTTP server`, `lock-free stack`, `Treiber stack`, `async middleware`, `schema migration`, `arena allocator`, `bump allocator`, `Coding exercises`, `Rust practice`, `hands-on`, `workshop`
