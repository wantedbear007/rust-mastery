# Logging in Rust

> *"You can't debug what you can't see. Logging is your first line of defense."*

## Overview

Logging records events from your application for debugging, monitoring, and auditing. Rust's logging ecosystem is built around the `log` crate facade and various backends.

## The log Crate

The `log` crate provides a logging facade:

```rust
use log::{info, warn, error, debug, trace};

fn process(data: &str) {
    info!("processing data: {}", data);
    // ...
    warn!("data might be invalid: {}", data);
}
```

## Backends

| Crate | Description |
|-------|-------------|
| **env_logger** | Simple environment-variable configured logger |
| **log4rs** | Log4j-style configuration (file, rotation) |
| **tracing-subscriber** | Structured tracing (recommended for new projects) |
| **slog** | Structured, composable logging |

## Configuration

### env_logger

```bash
RUST_LOG=info cargo run
RUST_LOG=myapp=debug,other=warn cargo run
```

### tracing-subscriber (recommended)

```rust
use tracing_subscriber::EnvFilter;

tracing_subscriber::fmt()
    .with_env_filter(EnvFilter::from_default_env())
    .json()
    .init();
```

## Best Practices

1. Use structured logging (JSON) in production
2. Log at appropriate levels
3. Include context (request IDs, user IDs)
4. Never log secrets (passwords, tokens)
5. Use async-aware loggers (tracing works with Tokio)
6. Consider log rotation in production

## Keywords

logging, log, env_logger, log4rs, slog, tracing, structured logging, JSON logging, log levels, observability, debugging
