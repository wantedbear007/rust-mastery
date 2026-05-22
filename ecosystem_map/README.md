# Rust Ecosystem Map

> *"The Rust ecosystem is vast and rapidly evolving. Knowing which crate to reach for is a skill that separates productive Rust developers from lost ones."*

A comprehensive guide to the Rust crate ecosystem, covering the most important libraries, how to evaluate crates, and detailed comparisons between popular alternatives.

---

## Table of Contents

- [How to Choose Crates](#how-to-choose-crates)
- [Crate Maturity Assessment](#crate-maturity-assessment)
- [Web Frameworks](#web-frameworks)
- [Async Runtimes](#async-runtimes)
- [Database Drivers & ORMs](#database-drivers--orms)
- [Serialization](#serialization)
- [CLI Applications](#cli-applications)
- [Logging & Tracing](#logging--tracing)
- [Error Handling](#error-handling)
- [Testing & Benchmarking](#testing--benchmarking)
- [HTTP Clients](#http-clients)
- [Parsing & Lexing](#parsing--lexing)
- [Cryptography](#cryptography)
- [Graphics & GUI](#graphics--gui)
- [Game Development](#game-development)
- [Embedded Systems](#embedded-systems)
- [Build Tools & Automation](#build-tools--automation)
- [Data Structures](#data-structures)
- [Concurrency & Parallelism](#concurrency--parallelism)

---

## How to Choose Crates

### Evaluation Criteria

| Factor | What to Check | Red Flags |
|--------|---------------|-----------|
| **Maintenance** | Recent commits, issue response time | 2+ years without updates |
| **Popularity** | Downloads, GitHub stars, dependents | < 10K downloads/month for critical infra |
| **Documentation** | rustdocs, examples, book, guides | No docs or only inline comments |
| **Safety** | Unsafe usage, audit history | Large unsafe blocks with no SAFETY comments |
| **API Design** | Ergonomics, consistency | Panic-heavy API, confusing naming |
| **Dependencies** | Dependency tree size | Hundreds of transitive deps for simple task |
| **License** | Compatible with your project | Unusual or missing license |
| **Platform Support** | Targets tested | Windows-only for a cross-platform need |

### Decision Framework

```rust
// Before adding a crate, ask:
// 1. Do I really need it? (std covers a lot)
// 2. Is this the de facto standard? (serde, tokio, reqwest)
// 3. Is it actively maintained? (check crates.io page)
// 4. Does it pull in too many deps? (use cargo tree)
// 5. Is there a simpler alternative with fewer deps?
```

### Minimal Dependency Philosophy

```toml
# Prefer std when possible
[dependencies]
# Instead of pulling in a crate, ask:
# - Can I use std::collections instead of a custom data structure?
# - Can I use std::net instead of a networking crate?
# - Can I use std::thread instead of a thread pool crate?
```

---

## Crate Maturity Assessment

### Tier 1: Bedrock (De Facto Standard)

These are universally trusted, battle-tested crates used in production everywhere:

| Crate | Category | Downloads | Why It's Tier 1 |
|-------|----------|-----------|-----------------|
| `serde` | Serialization | 200M+/month | The Rust serialization framework |
| `tokio` | Async runtime | 100M+/month | Industry standard async runtime |
| `reqwest` | HTTP client | 50M+/month | Built on tokio, ergonomic API |
| `clap` | CLI parsing | 30M+/month | Feature-rich, derive macro |
| `rayon` | Parallelism | 20M+/month | Data parallelism made safe |
| `anyhow` | Error handling | 40M+/month | Application error handling |
| `thiserror` | Error derive | 40M+/month | Library error derive macros |
| `tracing` | Observability | 30M+/month | Structured diagnostics |
| `regex` | Text processing | 30M+/month | Fast, safe regex engine |
| `chrono` | Date/time | 40M+/month | Date and time handling |
| `rand` | Random numbers | 50M+/month | Random number generation |

### Tier 2: Established (Production-Ready)

Well-maintained, widely used, but with viable alternatives:

| Crate | Category | Notes |
|-------|----------|-------|
| `axum` | Web framework | Rising star, ergonomic, tokio-native |
| `actix-web` | Web framework | Mature, extremely fast |
| `sqlx` | Database | Compile-time checked queries |
| `diesel` | ORM | Type-safe, mature, schema-first |
| `rusqlite` | SQLite | Direct SQLite bindings |
| `rustls` | TLS | Pure Rust TLS (vs openssl) |
| `tonic` | gRPC | gRPC framework |
| `hyper` | HTTP | Low-level HTTP (reqwest uses it) |
| `warp` | Web framework | Filter-based, composable |
| `image` | Image processing | Image loading/manipulation |
| `tower` | Middleware | Service abstraction layer |

### Tier 3: Niche & Emerging

Useful for specific domains, but evaluate carefully:

| Crate | Category | Notes |
|-------|----------|-------|
| `bevy` | Game engine | ECS-based, rapidly evolving |
| `egui` | GUI | Immediate mode, easy to use |
| `iced` | GUI | Elm-inspired, cross-platform |
| `tauri` | Desktop apps | Smaller alternative to Electron |
| `wasm-bindgen` | WASM | WASM interop |
| `yew` | WASM/UI | React-like WASM framework |
| `druid` | GUI | Data-oriented GUI |
| `nannou` | Creative coding | Generative art |

---

## Web Frameworks

### Axum vs Actix-web vs Warp vs Rocket

| Feature | Axum | Actix-web | Warp | Rocket |
|---------|------|-----------|------|--------|
| **Runtime** | Tokio | Tokio (own) | Tokio | Tokio/Rocket |
| **Style** | Tower-based, extractors | Actor-based, handlers | Filter composition | Attribute macros |
| **Performance** | Very fast | Fastest | Very fast | Fast |
| **Extractors** | From parts | From request | From filters | From request |
| **Middlewares** | Tower ecosystem | actix middleware | Built-in filters | Rocket fairings |
| **OpenAPI** | utoipa | paperclip | utoipa | Rocket docs |
| **Stability** | Stable (1.0+) | Mature | Stable | Unstable nightly |
| **Learning Curve** | Medium | Medium | High (filters) | Low (magic) |

### Recommendation

- **New projects in 2024+:** Start with Axum. It's the modern default — tokio-native, tower-based, excellent ergonomics.
- **Maximum throughput:** Actix-web. If you need every last request per second.
- **Prototypes:** Rocket's macros make setup trivial, but nightly requirement limits it.
- **Composable middlewares:** Warp's filter system is elegant but has a steep learning curve.

### Example: Axum

```rust
use axum::{Router, routing::get, extract::Path, response::Json};
use serde::Serialize;
use std::net::SocketAddr;

#[derive(Serialize)]
struct User { id: u32, name: String }

async fn get_user(Path(id): Path<u32>) -> Json<User> {
    Json(User { id, name: format!("User {id}") })
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/users/:id", get(get_user));
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    axum::serve(
        tokio::net::TcpListener::bind(addr).await.unwrap(),
        app,
    ).await.unwrap();
}
```

### Example: Actix-web

```rust
use actix_web::{web, App, HttpServer, Responder};

async fn greet(path: web::Path<String>) -> impl Responder {
    format!("Hello {}!", &path)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().route("/{name}", web::get().to(greet)))
        .bind(("127.0.0.1", 3000))?
        .run()
        .await
}
```

---

## Async Runtimes

### Tokio vs async-std vs smol

| Feature | Tokio | async-std | smol |
|---------|-------|-----------|------|
| **Status** | De facto standard | Maintained | Lightweight |
| **Work-stealing** | Yes (multi-threaded) | Yes | Yes |
| **I/O driver** | mio | async-io | async-io |
| **Ecosystem** | Massive | Moderate | Small |
| **File I/O** | Spawns blocking tasks | True async | True async |
| **Process mgmt** | Full support | Basic | Minimal |
| **Time** | Full support | Full support | Basic |

### Recommendation

**Use Tokio.** It's the default for a reason: massive ecosystem, excellent performance, extensive documentation, and the async runtime used by virtually every production Rust service.

Only consider alternatives for minimal-dependency projects (smol) or if you have specific constraints.

---

## Database Drivers & ORMs

### SQLx vs Diesel vs SeaORM vs sqlx

| Feature | SQLx | Diesel | SeaORM | rusqlite |
|---------|------|--------|--------|----------|
| **Type** | Async driver + query builder | ORM + query builder | Async ORM | SQLite driver |
| **Compile-time checking** | Yes (query! macro) | Yes | No | Runtime |
| **Async** | Native (tokio/async-std) | Blocking only | Async (via SQLx) | Blocking |
| **Migrations** | Built-in | Built-in | Built-in | Manual |
| **Runtime** | Any | Thread pool | Any | Any |
| **Learning curve** | Medium | High (DSL) | Medium | Low |

### Recommendation

- **SQLx** for most new projects — compile-time checked SQL, async, flexible, supports PostgreSQL/MySQL/SQLite.
- **Diesel** if you want a traditional ORM with a type-safe DSL and don't need async.
- **SeaORM** if you want an async ORM built on SQLx with a more ActiveRecord-like feel.
- **rusqlite** for simple SQLite usage.

### SQLx Example

```rust
use sqlx::postgres::PgPoolOptions;

#[derive(sqlx::FromRow, Debug)]
struct User { id: i32, name: String, email: String }

async fn query_users(pool: &sqlx::PgPool) -> Result<Vec<User>, sqlx::Error> {
    let users = sqlx::query_as::<_, User>(
        "SELECT id, name, email FROM users WHERE active = $1"
    )
    .bind(true)
    .fetch_all(pool)
    .await?;
    Ok(users)
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect("postgres://user:pass@localhost/db")
        .await?;
    let users = query_users(&pool).await?;
    println!("{users:?}");
    Ok(())
}
```

---

## Serialization

### serde + serde_json vs bincode vs msgpack vs protobuf vs flatbuffers

| Format | serde_json | bincode | rmp-serde | prost (protobuf) | flatbuffers |
|--------|-----------|---------|-----------|------------------|-------------|
| **Schema** | None | None | None | .proto required | .fbs required |
| **Size** | Large | Small | Small | Small | Medium |
| **Speed (encode)** | Fast | Very fast | Fast | Medium | Very fast |
| **Speed (decode)** | Fast | Very fast | Fast | Medium | Instant (zero-copy) |
| **Human-readable** | Yes | No | No | No | No |
| **Schema evolution** | Loose | None | None | Good | Good |

### Recommendation

- **serde_json** for APIs, config files, and any human-readable need.
- **bincode** for internal caching and IPC (minimal overhead).
- **protobuf** (via `prost` or `tonic`) for gRPC services and schema-enforced communication.
- **flatbuffers** for zero-copy deserialization in performance-critical paths.
- **MessagePack** (via `rmp-serde`) for JSON-like data with smaller wire size.

---

## CLI Applications

### clap vs structopt vs argh vs gumdrop

| Feature | clap | argh | gumdrop | lexopt |
|---------|------|------|---------|--------|
| **Style** | Builder + derive | Derive only | Derive only | Manual parsing |
| **Subcommands** | Full support | Supported | Supported | Manual |
| **Completions** | bash/zsh/fish/pwsh | Manual | Manual | None |
| **Help generation** | Automatic | Automatic | Automatic | Manual |
| **Dependencies** | Many | Minimal | Moderate | Zero (no deps) |

### Recommendation

**clap** (with derive feature) is the standard. It's feature-complete, well-documented, and generates shell completions.

```rust
use clap::Parser;

#[derive(Parser)]
#[command(name = "grep-tool", version, about = "A fast grep clone")]
struct Args {
    /// Pattern to search for
    pattern: String,

    /// Input file (defaults to stdin)
    #[arg(short, long)]
    file: Option<String>,

    /// Case insensitive search
    #[arg(short = 'i', long = "ignore-case")]
    case_insensitive: bool,

    /// Show context lines before and after
    #[arg(short = 'C', long = "context", default_value = "0")]
    context: usize,
}

fn main() {
    let args = Args::parse();
    // args.pattern, args.file, args.case_insensitive, args.context
}
```

---

## Logging & Tracing

### log vs tracing vs slog vs env_logger

| Feature | tracing | log | slog |
|---------|---------|-----|------|
| **Structured** | Yes (events/fibers) | No (strings only) | Yes |
| **Async-aware** | Native (span tracking) | No | Partial |
| **Instrumentation** | #[instrument], spans | Manual | Manual |
| **Subscribers** | tokio-rs/tracing-subscriber | Appenders | Drains |
| **Performance** | Excellent (filtered at source) | Good | Good |

### Recommendation

**tracing** is the modern standard. Use it for all new projects. The `log` crate is the old standard — `tracing` is backward compatible with the `log` API.

```rust
use tracing::{info, warn, error, debug, span, Level};
use tracing_subscriber::EnvFilter;

fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let user_id = 42;
    let span = span!(Level::INFO, "process_user", user_id);
    let _guard = span.enter();

    info!("Processing user");
    debug!(user_id, "Loaded user data");
    warn!("User has incomplete profile");
}
```

---

## Error Handling

### anyhow vs thiserror vs eyre vs color-eyre

| Feature | anyhow | thiserror | eyre | color-eyre |
|---------|--------|-----------|------|------------|
| **Use case** | Applications | Libraries | Applications | Applications |
| **Error type** | Dynamic (Box<dyn Error>) | Static (custom Error impl) | Dynamic with reports | Dynamic with color reports |
| **Backtrace** | Stable | Manual impl | Stable | Colorful, spans |
| **Context** | .context() | Can include fields | .wrap_err() | .wrap_err() with spans |

### Recommendation

- **thiserror** for libraries (define precise error types).
- **anyhow** for applications (convenient context attachment).
- **color-eyre** for CLI applications where you want beautiful error output.

```rust
// Library: use thiserror
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DatabaseError {
    #[error("connection failed: {0}")]
    Connection(String),
    #[error("query failed: {message}")]
    Query { message: String, code: i32 },
    #[error("not found")]
    NotFound,
}

// Application: use anyhow
use anyhow::{Context, Result};

fn read_config(path: &str) -> Result<String> {
    std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read config from {path}"))
}
```

---

## HTTP Clients

### reqwest vs ureq vs hyper vs curl-rust

| Feature | reqwest | ureq | hyper | curl-rust |
|---------|---------|------|-------|-----------|
| **Async** | Yes (tokio/native) | No (blocking) | Yes (core) | No |
| **TLS** | rustls/native-tls | rustls/native-tls | Manual | libcurl |
| **Cookies** | Built-in | Built-in | None | libcurl |
| **Redirects** | Built-in | Built-in | Manual | libcurl |
| **Streaming** | Yes | No | Yes | Yes |

### Recommendation

**reqwest** for almost everything. **ureq** for simple blocking scripts. **hyper** if you need low-level control.

---

## Parsing & Lexing

### nom vs pest vs combine vs logos

| Feature | nom | pest | combine | logos |
|---------|-----|------|---------|-------|
| **Style** | Parser combinators | PEG grammars | Parser combinators | Lexer generator |
| **Speed** | Very fast | Fast | Fast | Extremely fast |
| **Error handling** | Good | Good | Good | Basic |
| **Learning curve** | Steep | Medium | Medium | Low |

### Recommendation

- **nom** for maximum control and performance (most popular parser combinator).
- **pest** if you prefer writing PEG grammars.
- **logos** for fast lexing (tokenization) — combine with nom for parsing.
- **syn** for parsing Rust code specifically (it powers rust-analyzer).

---

## Cryptography

| Crate | Purpose | Notes |
|-------|---------|-------|
| `ring` | General crypto | Well-audited, hard to misuse |
| `rustls` | TLS | Pure Rust TLS (use instead of openssl) |
| `aes-gcm` / `chacha20poly1305` | AEAD | Specific cipher implementations |
| `ed25519-dalek` | Signatures | Ed25519 implementation |
| `argon2` / `bcrypt` | Password hashing | Key derivation |
| `x25519-dalek` | Key exchange | Curve25519 |

### Security Warning

Do not implement your own crypto. Use well-audited crates. Prefer `ring` or `rustls` over OpenSSL bindings for new projects.

---

## Graphics & GUI

| Crate | Type | Platform | Notes |
|-------|------|----------|-------|
| `egui` | Immediate mode GUI | Cross-platform | Easy to use, WebGPU support |
| `iced` | Retained mode GUI | Cross-platform | Elm architecture |
| `tauri` | Desktop apps | Cross-platform | Like Electron but Rust backend |
| `druid` | Data-oriented GUI | Cross-platform | Extensible widget system |
| `winit` | Window creation | Cross-platform | Low-level windowing |
| `wgpu` | Graphics API | Cross-platform | Modern GPU abstraction |

### Recommendation

- **egui** for tools and internal applications (immediate mode = simple).
- **tauri** for desktop apps with web frontends.
- **wgpu** for game/graphics engines.

---

## Game Development

| Crate | Purpose | Notes |
|-------|---------|-------|
| `bevy` | Game engine | ECS, modern, active |
| `ggez` | 2D game framework | Simple, SDL2-like |
| `macroquad` | 2D game framework | Minimal, easy to learn |
| `wgpu` | Graphics | Modern GPU API |
| `rapier` | Physics | 2D/3D physics engine |
| `kiss3d` | 3D graphics | Keep It Simple, 3D |

### Recommendation

**Bevy** is the most active and promising Rust game engine. For simple 2D games, `macroquad` or `ggez` are easier to start with.

---

## Embedded Systems

| Crate | Purpose | Notes |
|-------|---------|-------|
| `embedded-hal` | Hardware abstraction | Trait-based, platform-agnostic |
| `cortex-m` / `cortex-m-rt` | ARM Cortex-M | Startup code, HAL |
| `esp-rs` | ESP32 | Espressif ecosystem |
| `rtic` | Real-time | RTIC framework for concurrency |
| `embedded-graphics` | Display | 2D graphics for no-std |

---

## Build Tools & Automation

| Tool | Purpose | Notes |
|------|---------|-------|
| `cargo-watch` | Auto-rebuild | Watches for file changes |
| `cargo-expand` | Macro expansion | See what macros generate |
| `cargo-udeps` | Unused deps | Find unused dependencies |
| `cargo-audit` | Security audit | Check for vulnerable deps |
| `cargo-deny` | License/CVE check | CI-friendly policy checker |
| `cargo-nextest` | Test runner | Faster, better test runner |
| `cargo-criterion` | Benchmarks | Better benchmarking |
| `cargo-flamegraph` | Profiling | CPU flamegraphs |

---

## Data Structures

| Crate | Purpose | Notes |
|-------|---------|-------|
| `hashbrown` | HashMap | Swiss-table implementation (now in std) |
| `indexmap` | Ordered HashMap | HashMap with insertion order |
| `im` | Immutable data structures | Persistent collections |
| `smallvec` | Small vector optimization | Vec-like with inline storage |
| `arrayvec` | Fixed-capacity Vec | No heap allocation |
| `generational-arena` | Handle-based storage | Stable handles with generation IDs |
| `slotmap` | Sparse array with keys | Efficient sparse storage |
| `prio` | Priority queue | Binary heap alternatives |

---

## Concurrency & Parallelism

| Crate | Purpose | Notes |
|-------|---------|-------|
| `rayon` | Data parallelism | Work-stealing thread pool |
| `crossbeam` | Concurrent primitives | Channels, scoped threads, epoch GC |
| `parking_lot` | Synchronization | Faster mutex/rwlock than std |
| `dashmap` | Concurrent HashMap | Sharded, lock-free read |
| `tokio` | Async concurrency | Tasks, channels, I/O |
| `flume` | Channels | Fast multi-producer channels |
| `loom` | Concurrency testing | Model-check concurrent code |

---

## Dependency Management Best Practices

```toml
# Pin major versions, allow minor/patch
[dependencies]
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls"] }

# Use default-features = false to avoid pulling unnecessary features
# Prefer rustls over native-tls for portability

# Deny compilation of dependencies with vulnerabilities
# Add to .cargo/config.toml:
# [dependencies]
# cargo-audit = "0.20"
```

```bash
# Keep dependencies lean
cargo tree                   # View dependency tree
cargo tree -e no-dev         # Tree without dev deps
cargo udeps                  # Find unused dependencies
cargo audit                  # Check for vulnerabilities
cargo outdated               # List outdated deps
```

---

*The ecosystem evolves quickly. Check crates.io for latest versions and GitHub for recent maintenance activity. When in doubt, the community standard (serde, tokio, reqwest, clap, tracing, anyhow) is usually the right choice.*
