# Projects: Production-Grade Rust Applications

> *"Theory without practice is just entertainment. Build real things."*

## Overview

This section contains production-style mini-projects that combine everything you've learned. Each project is designed to teach real-world engineering practices: architecture, modularity, async patterns, logging, configuration, testing, and observability.

## Projects

| Project | What You'll Build | Key Concepts |
|---------|------------------|--------------|
| **cli_todo_app** | CLI TODO app | clap, serde, file I/O, CRUD, UUID |
| **tcp_chat_server** | Multi-client TCP chat | Tokio, broadcast, shared state, protocols |
| **task_manager_api** | REST API | Axum, CRUD, middleware, error handling |
| **websocket_chat** | WebSocket chat server | WS protocol, rooms, broadcast, Axum+WS |
| **auth_service** | Authentication service | JWT, bcrypt, middleware, RBAC, refresh tokens |
| **file_indexer** | File system indexer | Directory walking, hashing, notify, search |
| **mini_redis** | Redis-compatible server | RESP protocol, DashMap, TTL, command parsing |
| **worker_pool** | Concurrent worker pool | Channels, backpressure, graceful shutdown |
| **rate_limiter** | API rate limiter | Token bucket, sliding window, Axum middleware |
| **job_queue** | Job queue system | Producer-consumer, retry, scheduling, persistence |
| **distributed_cache** | Distributed cache | Consistent hashing, sharding, replication |

## How to Run

```bash
# CLI tools
cargo run -p cli-todo-app -- add "Learn Rust"
cargo run -p cli-todo-app -- list

# Servers (run in one terminal)
cargo run -p tcp-chat-server
cargo run -p task-manager-api
cargo run -p mini-redis

# Test projects
cargo test -p cli-todo-app
```

## Architecture Principles

Each project follows these patterns:
- **Separation of concerns** (modules for different responsibilities)
- **Error handling** (anyhow/thiserror, never unwrap in production)
- **Logging** (tracing for observability)
- **Graceful shutdown** (handle SIGINT/SIGTERM)
- **Configuration** (environment variables, CLI args)
- **Testing** (unit + integration tests)

## Learning Outcomes

By completing these projects, you will:
- Architect real Rust applications from scratch
- Implement async patterns correctly
- Handle errors in production contexts
- Write tests for networked applications
- Understand tradeoffs in concurrent design
- Build confidence to tackle production systems

## Prerequisites

Complete **beginner/**, **intermediate/**, and **advanced/** before building projects.

## Keywords

projects, production rust, CLI, REST API, WebSocket, TCP, authentication, JWT, rate limiting, job queue, distributed systems, caching, file system, worker pool, architecture, engineering practices
