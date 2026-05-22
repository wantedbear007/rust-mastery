# Tracing: Structured Diagnostics

> *"Logging tells you what happened. Tracing tells you the full story."*

## Overview

Tracing is structured, contextual diagnostics. Unlike simple logging, tracing records spans (units of work) with structured fields, enabling rich analysis of program behavior.

## Key Concepts

### Spans

Spans represent periods of time with context:

```rust
use tracing::{info_span, info};
use tracing_subscriber;

fn main() {
    tracing_subscriber::fmt::init();

    let span = info_span!("request", method = "GET", path = "/users");
    let _guard = span.enter();
    info!("processing request");
    // When _guard drops, the span ends
}
```

### Events

Events are single-point occurrences (like logs):

```rust
use tracing::{event, Level};
event!(Level::INFO, "user logged in", user_id = 42);
```

### Subscribers

Subscribers collect and output trace data:

```rust
tracing_subscriber::fmt()
    .with_env_filter("info,myapp=debug")
    .json()
    .init();
```

## Integration with Tokio

```rust
#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("tokio=trace,runtime=trace")
        .init();
    // Now you can see Tokio task scheduling
}
```

## Tokio-Console

For real-time async task inspection:

```bash
cargo install tokio-console
RUSTFLAGS="--cfg tokio_unstable" cargo run
tokio-console
```

## Best Practices

1. Add spans at function boundaries
2. Use structured fields (not string interpolation)
3. Set appropriate levels (error, warn, info, debug, trace)
4. Use env filters for runtime configurable verbosity
5. Never include sensitive data in trace fields

## Keywords

tracing, spans, events, subscriber, structured logging, observability, diagnostics, tokio-console, tracing-subscriber, env-filter
