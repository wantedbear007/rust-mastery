# Rate Limiter

A configurable rate limiter implementing token bucket and sliding window algorithms, designed as reusable Axum middleware. This project teaches traffic shaping, concurrency-safe counters, and middleware patterns in Rust.

## Overview

This project implements server-side rate limiting to protect API resources from abuse and ensure fair usage. It provides multiple rate limiting algorithms (token bucket and sliding window) that can be applied as Axum middleware layers or used independently as library components. The implementation is fully concurrent using DashMap for per-client tracking, supports configurable limits, burst allowances, and cleanup of stale entries. Rate limiting is a critical component of production APIs and this project demonstrates how to build it correctly in Rust.

## Architecture

```
src/
├── main.rs      — Rate limiter algorithms, middleware integration, configuration
```

**Planned module structure** (as the project requires implementation):
- `token_bucket.rs` — Token bucket algorithm: refill rate, burst capacity, atomic consumption
- `sliding_window.rs` — Sliding window log: timestamp-based request tracking
- `middleware.rs` — Axum middleware that extracts client ID and enforces limits
- `config.rs` — RateLimiterConfig with per-route or per-key limits
- `storage.rs` — Backend abstraction for counter storage (in-memory, Redis)

**Token Bucket Algorithm**:
- Each client (identified by IP, API key, or user ID) has a bucket with `capacity` tokens
- Tokens refill at a fixed `rate` per second, up to the bucket capacity
- Each request consumes one token
- If the bucket is empty, the request is rejected with HTTP 429 Too Many Requests
- Burst traffic is absorbed by accumulated tokens, but sustained traffic is limited

**Sliding Window Algorithm**:
- Each client has a sliding window of the last `window_size` seconds
- A request is allowed if the count in the current window is below the limit
- More memory-efficient than fixed window, avoids boundary spikes

## How to Run

```bash
# Start an example server with rate limiting
cargo run -p rate-limiter

# Server starts on http://127.0.0.1:3000
```

### Testing Rate Limiting

```bash
# Send rapid requests to trigger rate limiting
for i in $(seq 1 20); do curl -s -o /dev/null -w "%{http_code}\n" http://127.0.0.1:3000/api/test; done
# Expect 200 for allowed requests, 429 when limited
```

## API Documentation

### Rate Limiter Configuration

```rust
use rate_limiter::{RateLimiter, TokenBucketConfig, RateLimiterLayer};

// Token bucket: 10 requests/second, burst up to 20
let config = TokenBucketConfig::new(10, 20);
let limiter = RateLimiter::token_bucket(config);

// Sliding window: 100 requests per 60-second window
let config = SlidingWindowConfig::new(100, Duration::from_secs(60));
let limiter = RateLimiter::sliding_window(config);

// Apply as Axum middleware
let app = Router::new()
    .route("/api/secure", get(secure_handler))
    .layer(RateLimiterLayer::new(limiter));

// Per-route limits
let app = Router::new()
    .route("/api/public", get(public_handler))  // no limit
    .route("/api/auth", get(auth_handler))
        .layer(RateLimiterLayer::new(RateLimiter::token_bucket(20, 40)))
    .route("/api/admin", get(admin_handler))
        .layer(RateLimiterLayer::new(RateLimiter::token_bucket(5, 10)));
```

### Configuration Parameters

| Parameter      | Type        | Default | Description                           |
|----------------|-------------|---------|---------------------------------------|
| `capacity`     | `u64`       | 10      | Maximum burst size (token bucket)     |
| `refill_rate`  | `u64`       | 10      | Tokens added per second               |
| `window_size`  | `Duration`  | 60s     | Time window for sliding window algo   |
| `max_requests` | `u64`       | 100     | Max requests per window               |
| `cleanup_interval` | `Duration` | 300s | How often to purge stale entries      |

### HTTP Headers

The middleware sets standard rate limit headers on each response:

| Header                    | Description                        |
|---------------------------|------------------------------------|
| `X-RateLimit-Limit`       | Max requests allowed in the window |
| `X-RateLimit-Remaining`   | Requests remaining in the window   |
| `X-RateLimit-Reset`       | Time (epoch) when the limit resets |
| `Retry-After`             | Seconds to wait on 429 response    |

## File Structure

```
rate_limiter/
├── Cargo.toml    — Axum, tokio, dashmap, chrono, tracing, anyhow
└── src/
    └── main.rs   — Token bucket, sliding window, middleware, cleanup task
```

## Key Rust Concepts Demonstrated

- **Axum Middleware**: Custom middleware using `Layer` and `Service` traits from Tower
- **DashMap**: Concurrent hashmap for per-client rate limit state
- **Token Bucket Algorithm**: Classic rate limiting with refill logic and burst handling
- **Sliding Window Algorithm**: Timestamp-based request tracking with log cleanup
- **Atomic Operations**: `AtomicU64` for thread-safe token counters
- **Background Cleanup Tasks**: Tokio spawn for periodic stale entry removal
- **Instant Timing**: `tokio::time::Instant` for precise interval tracking
- **HTTP Response Manipulation**: Setting response headers and status codes in middleware
- **Type-safe Configuration**: Builder pattern or config structs for algorithm parameters
- **Extractor Pattern**: Client identification via IP, API key header, or custom extractor
- **Trait-based Design**: Common `RateLimiter` trait with multiple implementations

## Learning Outcomes

After completing this project, you will be able to:
- Implement token bucket and sliding window rate limiting algorithms
- Build custom Axum/Tower middleware for cross-cutting concerns
- Use DashMap for concurrent state with per-key granularity
- Design rate limiting for different tiers (free/pro users, endpoints)
- Set standard rate limit HTTP headers on API responses
- Implement background cleanup tasks for memory management
- Use atomic operations for lock-free counter updates
- Apply middleware conditionally per route based on configuration

## Extension Ideas

- Add Redis-backed rate limiting for multi-server deployments
- Implement distributed rate limiting with consistent hashing
- Add per-IP, per-user, and per-API-key rate limit tiers
- Implement adaptive rate limiting based on server load
- Add a `X-RateLimit-Strategy` header (token-bucket vs sliding-window)
- Implement rate limit estimation (like GitHub's GraphQL API)
- Add rate limit exemptions for trusted clients
- Implement a mutex-based variant for comparison with lock-free DashMap
- Add a CLI tool to configure rate limit rules dynamically

## Troubleshooting

| Problem                          | Solution                                               |
|----------------------------------|--------------------------------------------------------|
| 429 errors when they shouldn't   | Check `capacity` and `refill_rate` configuration       |
| Stale entries use too much memory | Reduce `cleanup_interval` or set `max_clients` limit   |
| Middleware not applied           | Check layer ordering — add before routes               |
| Headers missing from response    | Ensure middleware writes headers before body is sent    |
| Thread contention                | DashMap is sharded; increase shard count if needed     |
| Clock skew issues                | Use `Instant` (monotonic) instead of `SystemTime`      |

## Keywords

rate limiter, token bucket, sliding window, Axum middleware, Tower, DashMap, throttling, API protection, traffic shaping, 429 Too Many Requests, backpressure, concurrent state, atomic counters, burst handling, per-client limiting, rate limit headers, DOS protection

## Related Modules

Complete these before starting this project:
- **advanced/async_tokio** — Async task spawning for cleanup operations
- **advanced/arc_mutex** — Understanding shared state vs DashMap approach
- **advanced/web_server** — HTTP server patterns with Axum
- **projects/task_manager_api** — Axum middleware and state management
- **projects/worker_pool** — Concurrent execution patterns
