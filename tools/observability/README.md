# Observability: Understanding Production Systems

> *"Observability is about asking new questions without deploying new code."*

## Overview

Observability goes beyond logging to give you deep insight into production systems. It has three pillars: **metrics**, **tracing**, and **logging**.

## The Three Pillars

### 1. Metrics
Aggregated numerical data over time:

```rust
use metrics::{counter, gauge, histogram};

// Count requests
counter!("http_requests_total", 1, "method" => "GET");

// Track active connections
gauge!("active_connections", current_count as f64);

// Measure latency
histogram!("request_latency_seconds", 0.042);
```

### 2. Distributed Tracing
End-to-end request tracing across services:

```rust
use opentelemetry::{global, trace::Tracer as _};
use opentelemetry_jaeger::new_pipeline;

let tracer = new_pipeline()
    .with_service_name("my-service")
    .install_simple()?;
```

### 3. Structured Logging
Already covered in the logging section — but critical for observability.

## Tools

| Tool | Purpose |
|------|---------|
| **Prometheus** | Metrics collection and alerting |
| **Grafana** | Metrics visualization |
| **Jaeger/Zipkin** | Distributed tracing |
| **OpenTelemetry** | Unified observability framework |
| **Datadog** | Commercial observability platform |

## Rust Crates

```toml
[dependencies]
metrics = "0.22"
metrics-exporter-prometheus = "0.14"
opentelemetry = "0.22"
opentelemetry-jaeger = "0.21"
tracing-opentelemetry = "0.23"
```

## Health Endpoints

```rust
// Axum health check
async fn health() -> impl IntoResponse {
    StatusCode::OK
}

// Prometheus metrics endpoint
async fn metrics() -> impl IntoResponse {
    metrics_exporter_prometheus::PrometheusBuilder::new()
        .build()
        .render()
}
```

## Keywords

observability, metrics, tracing, logging, prometheus, grafana, jaeger, opentelemetry, monitoring, alerting, production, SRE
