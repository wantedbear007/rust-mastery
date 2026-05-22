# Mini Redis

An in-memory key-value store implementing a subset of the Redis protocol (RESP), featuring concurrent access, TTL-based expiration, and support for core Redis commands. This project teaches building networked data stores in Rust.

## Overview

This project implements a minimal Redis-compatible server from scratch. It speaks the Redis Serialization Protocol (RESP) over TCP, allowing standard Redis clients like `redis-cli` to connect and issue commands. The implementation covers core data structures (strings, lists, hashes), TTL-based key expiration, concurrent read/write access with DashMap, and support for common commands like `GET`, `SET`, `DEL`, `EXPIRE`, `TTL`, `INCR`, `LPUSH`, `LRANGE`, and `HSET`. This project demonstrates how to design and implement a networked data store with production considerations like concurrency and memory management.

## Architecture

```
src/
├── main.rs      — TCP server, RESP protocol parser, command execution, key-value store
```

**Planned module structure** (as the project requires implementation):
- `resp.rs` — RESP protocol parser: encoder and decoder for bulk strings, arrays, errors, integers
- `commands.rs` — Command dispatch: mapping Redis command strings to handler functions
- `store.rs` — In-memory key-value store with DashMap, TTL tracking, type-aware values
- `server.rs` — TCP listener, connection handling, per-connection command processing

**Request Flow**:
1. TCP connection accepted by Tokio `TcpListener`
2. RESP frame is read from the socket using `BufReader`
3. Frame is parsed into a `RedisCommand` enum (GET, SET, DEL, etc.)
4. Command is dispatched to the store handler
5. Store performs the operation and returns a response value
6. Response is encoded as a RESP frame and written back to the socket

**Storage Engine**: Uses `DashMap<String, Value>` for concurrent access without a global Mutex lock. `Value` is an enum supporting `String`, `Integer`, `List`, `Hash`, and `Nil` variants. TTL is tracked with a background tokio task that periodically cleans expired keys. Each key stores its expiration timestamp alongside the value.

## How to Run

```bash
# Start the Mini Redis server
cargo run -p mini-redis

# Server starts on 127.0.0.1:6379 (default Redis port)
```

### Testing with redis-cli

```bash
# Connect with the official Redis CLI
redis-cli -p 6379

# Try these commands:
SET mykey "Hello World"
GET mykey
EXPIRE mykey 60
TTL mykey
INCR counter
LPUSH mylist "a" "b" "c"
LRANGE mylist 0 -1
HSET myhash field1 "value1"
HGET myhash field1
KEYS *
FLUSHALL
```

## API Documentation

### Supported Commands

| Command        | Arguments                          | Description                          |
|----------------|------------------------------------|--------------------------------------|
| `PING`         | `[message]`                        | Returns PONG or the given message    |
| `GET`          | `key`                              | Get the value of a key               |
| `SET`          | `key value [EX seconds]`           | Set a key's value with optional TTL  |
| `DEL`          | `key [key ...]`                    | Delete one or more keys              |
| `EXISTS`       | `key [key ...]`                    | Check if keys exist                  |
| `EXPIRE`       | `key seconds`                      | Set a key's time-to-live in seconds  |
| `TTL`          | `key`                              | Get remaining TTL of a key           |
| `INCR`         | `key`                              | Increment a numeric value            |
| `DECR`         | `key`                              | Decrement a numeric value            |
| `LPUSH`        | `key value [value ...]`            | Prepend values to a list             |
| `RPUSH`        | `key value [value ...]`            | Append values to a list              |
| `LRANGE`       | `key start stop`                   | Get a range of elements from a list  |
| `LLEN`         | `key`                              | Get the length of a list             |
| `HSET`         | `key field value`                  | Set a field in a hash                |
| `HGET`         | `key field`                        | Get a field from a hash              |
| `HDEL`         | `key field [field ...]`            | Delete fields from a hash            |
| `KEYS`         | `pattern`                          | Find keys matching a glob pattern    |
| `FLUSHALL`     |                                    | Remove all keys                      |
| `DBSIZE`       |                                    | Return the number of keys            |

## File Structure

```
mini_redis/
├── Cargo.toml    — Tokio, bytes, dashmap, chrono, tracing, anyhow
└── src/
    └── main.rs   — TCP server, RESP parser, command dispatch, KV store, TTL management
```

## Key Rust Concepts Demonstrated

- **RESP Protocol**: Implementing a text/binary network protocol with frame parsing and serialization
- **DashMap**: Lock-free concurrent hashmap for performant concurrent access
- **Tokio TCP**: Async TCP listener and connection handling with Tokio
- **Frame-based I/O**: Reading and writing structured protocol frames over TCP
- **Protocol Encoding/Decoding**: Parsing RESP bulk strings, arrays, errors, and integers
- **Command Pattern**: Enum-based command dispatch mapping protocol commands to handlers
- **Background Tasks**: Spawning a tick-based task for expired key cleanup
- **Type System Design**: `Value` enum representing Redis data types (String, List, Hash, etc.)
- **Concurrent State Management**: Atomic operations on shared store without a global lock
- **TTL/Expiry**: Tracking key expiration timestamps and periodic cleanup cycles
- **Tracing**: Structured logging for connection lifecycle and command execution

## Learning Outcomes

After completing this project, you will be able to:
- Implement a custom network protocol parser (RESP)
- Build a concurrent key-value store using DashMap
- Handle multiple concurrent client connections with Tokio
- Design and implement command dispatch systems
- Manage key expiration with background cleanup tasks
- Encode and decode structured network protocol frames
- Work with binary-safe bulk strings and protocol types
- Build production-ready networked data stores

## Extension Ideas

- Implement Redis transactions (MULTI/EXEC)
- Add sorted sets (ZADD, ZRANGE, ZSCORE)
- Implement pub/sub (SUBSCRIBE, PUBLISH)
- Add AOF (Append-Only File) persistence
- Implement RDB snapshot persistence
- Add client authentication (AUTH command)
- Implement blocking operations (BLPOP, BRPOP)
- Add pipeline support for batch command processing
- Implement Redis cluster sharding
- Add a monitor mode for command logging

## Troubleshooting

| Problem                              | Solution                                              |
|--------------------------------------|-------------------------------------------------------|
| redis-cli connection refused         | Ensure `cargo run -p mini-redis` is running           |
| Protocol errors                      | Check RESP frame boundaries (CRLF termination)        |
| Keys not expiring                    | Verify EXPIRE is called and cleanup task is running   |
| High memory usage                    | Keys with no TTL accumulate; add max-memory policy     |
| Concurrent access panics             | DashMap handles concurrency; check for value type mismatches |
| Command not supported                | Check the supported commands list or implement it     |

## Keywords

Redis, RESP protocol, key-value store, in-memory database, DashMap, Tokio, TCP server, TTL, expiration, CRDT, data store, concurrent access, lock-free, protocol parser, command dispatch, caching, INCR, LPUSH, HSET, networking

## Related Modules

Complete these before starting this project:
- **advanced/async_tokio** — Tokio async runtime fundamentals
- **advanced/networking** — TCP socket programming
- **advanced/tcp_server** — Building TCP servers with Tokio
- **advanced/serialization** — Data serialization and protocol encoding
- **projects/tcp_chat_server** — TCP connection handling and Tokio patterns
- **projects/worker_pool** — Concurrent task execution patterns (concurrent)
