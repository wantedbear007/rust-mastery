# Tools: Rust Ecosystem Tooling

> *"Great engineers are defined by the tools they master."*

## Overview

This section covers essential Rust development tools for benchmarking, profiling, logging, tracing, and observability. These tools separate production engineers from hobbyists.

## Categories

### Benchmarking

| Tool | Purpose | How to Use |
|------|---------|-----------|
| **criterion** | Statistical benchmarking | `cargo bench` with criterion setup |
| **cargo bench** | Built-in benchmarking | Nightly-only, or use criterion |
| **hyperfine** | Binary benchmarking | External CLI tool |

### Profiling

| Tool | Purpose | How to Use |
|------|---------|-----------|
| **perf** | CPU profiling (Linux) | `perf record ./binary && perf report` |
| **flamegraph** | Visual profiling | `cargo flamegraph` |
| **DHAT** | Heap profiling | Valgrind tool for allocations |
| **cachegrind** | Cache profiling | Cache misses analysis |

### Tracing

| Tool | Purpose | How to Use |
|------|---------|-----------|
| **tracing** | Structured diagnostics | `tracing::info!`, `tracing::span!` |
| **tracing-subscriber** | Log/trace collection | Configure in main.rs |
| **tokio-console** | Async runtime inspector | Real-time task monitoring |

### Logging

| Tool | Purpose | How to Use |
|------|---------|-----------|
| **tracing** + **tracing-subscriber** | Structured logging | JSON logs, env filters |
| **log** crate | Simple logging | `log::info!` macros |

### Observability

| Tool | Purpose | How to Use |
|------|---------|-----------|
| **OpenTelemetry** | Distributed tracing | Export to Jaeger/Zipkin |
| **metrics** | Application metrics | Prometheus integration |
| **console** | Debug logging | wasm/async debugging |

## Cargo Commands Cheat Sheet

```bash
# Code quality
cargo clippy                  # Lint your code
cargo fmt                     # Format your code
cargo fix                     # Auto-fix warnings

# Building
cargo build                   # Debug build
cargo build --release         # Release build
cargo check                   # Fast compile check (no binary)

# Testing
cargo test                    # Run all tests
cargo test -- --nocapture     # Show stdout
cargo nextest run             # Faster test runner

# Analysis
cargo expand                  # Expand macros (needs cargo-expand)
cargo audit                   # Check for security vulnerabilities
cargo outdated                # Check for outdated dependencies
cargo udeps                   # Find unused dependencies

# Profiling
cargo bench                   # Run benchmarks
cargo flamegraph              # Generate flamegraph (needs cargo-flamegraph)

# Async debugging
cargo install tokio-console   # Async task inspector
```

## Setup

```bash
# Essential tools
rustup component add clippy rustfmt
cargo install cargo-expand cargo-audit cargo-udeps cargo-nextest cargo-criterion
```

## Keywords

tools, benchmarking, profiling, tracing, logging, observability, cargo, clippy, rustfmt, criterion, flamegraph, perf, tokio-console, metrics, opentelemetry, cargo-commands, cargo-expand, cargo-watch, cargo-nextest
