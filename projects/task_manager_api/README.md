# Task Manager API

A RESTful task management API built with Axum, featuring CRUD operations, middleware layers, authentication, database integration, and structured error handling. This project demonstrates production-grade web server patterns in Rust.

## Overview

This project builds a full-featured HTTP API for managing tasks. It uses the Axum web framework (built on top of Tower and Hyper) to provide a robust, modular web server. The API supports creating, reading, updating, and deleting tasks with user authentication, request validation, structured JSON responses, and middleware-based cross-cutting concerns like logging, CORS, and error handling. This project bridges the gap between tutorial-level Rust and real-world backend development.

## Architecture

```
src/
├── main.rs      — Router setup, middleware stack, server startup, route handlers
```

**Planned module structure** (as the project requires implementation):
- `handlers/` — Route handler functions for each endpoint
- `models/` — Data structures for tasks, users, request/response types
- `middleware/` — Auth, logging, rate limiting middleware
- `db/` — Database connection pool and query logic
- `errors/` — Custom error types implementing `IntoResponse`

**Request Lifecycle**:
1. HTTP request arrives at the Axum router
2. Request passes through the middleware stack (tracing, CORS, auth)
3. Router matches the path and method, extracts path/query parameters
4. Handler function processes the request, interacts with database
5. Response is serialized to JSON and returned through the middleware chain

**Key Dependencies**: Axum for routing, Tokio for async runtime, Tower/Tower-HTTP for middleware, Serde for JSON serialization, UUID for task IDs, Chrono for timestamps, and Thiserror for structured errors.

## How to Run

```bash
# Start the API server
cargo run -p task-manager-api

# Server starts on http://127.0.0.1:3000 by default
```

## API Documentation

### Planned Endpoints

| Method   | Path                    | Description               |
|----------|-------------------------|---------------------------|
| `GET`    | `/tasks`                | List all tasks            |
| `POST`   | `/tasks`                | Create a new task         |
| `GET`    | `/tasks/:id`            | Get a task by ID          |
| `PUT`    | `/tasks/:id`            | Update a task             |
| `DELETE` | `/tasks/:id`            | Delete a task             |
| `POST`   | `/tasks/:id/complete`   | Mark task as complete     |
| `GET`    | `/health`               | Health check endpoint     |

### Example Request/Response

```json
POST /tasks
{
  "title": "Implement auth middleware",
  "description": "Add JWT-based authentication",
  "priority": "high"
}

Response 201:
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "title": "Implement auth middleware",
  "description": "Add JWT-based authentication",
  "priority": "high",
  "completed": false,
  "created_at": "2026-05-22T10:00:00Z",
  "updated_at": "2026-05-22T10:00:00Z"
}
```

## File Structure

```
task_manager_api/
├── Cargo.toml    — Axum, Tokio, Tower, Serde, UUID, Chrono, Thiserror
└── src/
    └── main.rs   — Application setup: router, middleware, handlers, startup
```

## Key Rust Concepts Demonstrated

- **Axum Framework**: Router, extractors (Query, Path, Json, State), handlers, responses
- **Tower Middleware**: Layered middleware architecture with `tower::ServiceBuilder`
- **Tower-HTTP**: CORS, tracing/logging middleware from `tower-http`
- **Structured Error Handling**: Custom error enums with `IntoResponse` impl using `thiserror`
- **Shared Application State**: `Arc<AppState>` with database pools and configuration
- **Async Request Processing**: All handlers are async functions with `tokio`
- **Serde Serialization**: Request deserialization and response serialization
- **UUID Identifiers**: Resource identification with UUIDv4
- **Chrono Timestamps**: Created/updated at tracking
- **Status Codes**: Proper HTTP status codes for each operation (200, 201, 204, 400, 404, 500)
- **Tracing Integration**: Request-scoped logging with trace spans

## Learning Outcomes

After completing this project, you will be able to:
- Build RESTful APIs with Axum including CRUD endpoints
- Implement middleware layers for logging, auth, and CORS
- Design structured error handling with custom error types
- Use Tower's service abstraction for composable middleware
- Extract data from request paths, query strings, and JSON bodies
- Manage application state across concurrent requests
- Write testable async handler functions
- Integrate with databases using connection pools

## Extension Ideas

- Add pagination with `page` and `per_page` query parameters
- Implement filtering by status, priority, or date range
- Add sorting by creation date, priority, or title
- Implement user authentication with JWT tokens
- Add task dependencies and subtask relationships
- Implement tagging/categorization with many-to-many relationships
- Add search functionality with full-text search
- Write integration tests using `tower-test` or `reqwest`
- Add OpenAPI documentation generation with `utoipa`
- Implement rate limiting per API key

## Troubleshooting

| Problem                          | Solution                                               |
|----------------------------------|--------------------------------------------------------|
| Port already in use              | Change the bind address or kill the existing process   |
| CORS errors                      | Update tower-http CORS configuration for your frontend |
| JSON parse errors                | Check request body matches the expected schema         |
| Route matching issues            | Ensure routes are registered in the correct order      |
| Middleware ordering problems     | Add `Layer` after routes, ServiceBuilder before router |

## Keywords

Axum, REST API, HTTP server, middleware, Tower, Tower-HTTP, CORS, serialization, CRUD, task management, router, extractor, handler, state management, Serde, JSON API, web framework, async handlers

## Related Modules

Complete these before starting this project:
- **advanced/web_server** — HTTP fundamentals and web server architecture
- **advanced/async_tokio** — Async runtime basics for request handling
- **advanced/serialization** — JSON serialization with Serde
- **advanced/database** — Database connectivity patterns
- **intermediate/traits** — Implementing `IntoResponse` and `FromRequest`
- **projects/tcp_chat_server** — Async networking and Tokio patterns
- **projects/auth_service** — JWT authentication middleware (concurrent)
