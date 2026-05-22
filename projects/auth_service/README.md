# Auth Service

A standalone authentication service built with Axum, featuring JWT-based access tokens, bcrypt password hashing, refresh token rotation, and role-based access control (RBAC). This project teaches production authentication patterns in Rust.

## Overview

This project implements a complete authentication system suitable for microservice architectures. It provides user registration, login, token refresh, and logout endpoints with industry-standard security practices. Passwords are hashed with bcrypt (cost factor 12), access tokens use short-lived JWTs (15 minutes), and refresh tokens enable secure session extension without requiring users to re-authenticate. The service demonstrates how to build middleware for protected routes and implement role-based authorization checks.

## Architecture

```
src/
├── main.rs      — Route setup, middleware stack, handlers, token logic, password hashing
```

**Planned module structure** (as the project requires implementation):
- `auth.rs` — JWT creation, validation, refresh logic
- `handlers.rs` — Route handlers for register, login, refresh, logout, profile
- `middleware.rs` — Auth middleware extracting and validating Bearer tokens
- `models.rs` — User, claims, token response structs
- `errors.rs` — Auth-specific error types
- `db.rs` — User storage and lookup

**Token Flow**:
1. User registers with email/password → password is bcrypt-hashed → user stored
2. User logs in → password verified → server issues `access_token` (15min) + `refresh_token` (7 days)
3. Client includes `Authorization: Bearer <access_token>` in subsequent requests
4. Auth middleware validates JWT signature, expiry, extracts user claims
5. When access token expires, client sends `refresh_token` to `/auth/refresh`
6. Server validates refresh token, issues a new access/refresh token pair
7. On logout, refresh token is invalidated (server-side blacklist)

## How to Run

```bash
# Start the auth service
cargo run -p auth-service

# Server starts on http://127.0.0.1:3000
```

Set the JWT secret via environment variable:
```bash
JWT_SECRET="your-256-bit-secret" cargo run -p auth-service
```

## API Documentation

### Endpoints

| Method   | Path                | Auth Required | Description               |
|----------|---------------------|---------------|---------------------------|
| `POST`   | `/auth/register`    | No            | Create a new user account |
| `POST`   | `/auth/login`       | No            | Authenticate and get tokens |
| `POST`   | `/auth/refresh`     | No            | Refresh access token      |
| `POST`   | `/auth/logout`      | Yes           | Invalidate refresh token  |
| `GET`    | `/auth/profile`     | Yes           | Get current user profile  |
| `GET`    | `/admin/users`      | Admin         | List all users (admin)    |

### Request/Response Examples

```json
POST /auth/register
{
  "email": "alice@example.com",
  "password": "SecureP@ss123",
  "name": "Alice Smith"
}

Response 201:
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "email": "alice@example.com",
  "name": "Alice Smith",
  "role": "user",
  "created_at": "2026-05-22T10:00:00Z"
}

POST /auth/login
{
  "email": "alice@example.com",
  "password": "SecureP@ss123"
}

Response 200:
{
  "access_token": "eyJhbGciOiJIUzI1NiIs...",
  "refresh_token": "dGhpcyBpcyBhIHJlZnJl...",
  "expires_in": 900,
  "token_type": "Bearer"
}
```

## File Structure

```
auth_service/
├── Cargo.toml    — Axum, Tokio, jsonwebtoken, bcrypt, Serde, UUID, Chrono
└── src/
    └── main.rs   — Full auth service: routes, handlers, JWT, bcrypt, middleware
```

## Key Rust Concepts Demonstrated

- **JWT Implementation**: Creating, signing, and validating JWTs with `jsonwebtoken` crate
- **Password Hashing**: Secure password storage with bcrypt (cost factor, salt generation)
- **Axum Middleware**: Custom middleware for token extraction and role verification
- **Middleware Parameters**: Passing state (JWT secret, user store) through middleware
- **Refresh Token Rotation**: Issuing new token pairs, invalidating old refresh tokens
- **Role-Based Access Control**: `user` and `admin` roles with route-level guards
- **Structured Error Responses**: Auth-specific errors with proper HTTP status codes
- **Environment Configuration**: Loading secrets from environment variables
- **Async Handler Patterns**: State extraction, error handling, response generation
- **Security Best Practices**: Short-lived tokens, bcrypt cost factor, bearer scheme
- **Thiserror**: Type-safe error enums with Display impl and IntoResponse conversion

## Learning Outcomes

After completing this project, you will be able to:
- Implement JWT-based authentication with access and refresh tokens
- Hash and verify passwords securely with bcrypt
- Build Axum middleware for request authentication
- Implement role-based access control for different route tiers
- Handle token refresh and rotation securely
- Configure application secrets via environment variables
- Return structured JSON error responses from an API
- Design auth flows suitable for production microservices

## Extension Ideas

- Add OAuth2 integration (Google, GitHub login)
- Implement email verification via confirmation tokens
- Add multi-factor authentication (TOTP)
- Store users and sessions in a database instead of in-memory
- Add password reset flow with email tokens
- Implement API key authentication for service-to-service calls
- Add session management endpoint (list active sessions, revoke)
- Implement account lockout after failed login attempts
- Add audit logging for auth events

## Troubleshooting

| Problem                          | Solution                                               |
|----------------------------------|--------------------------------------------------------|
| JWT secret not set               | Set `JWT_SECRET` environment variable                  |
| Token expired                    | Use `/auth/refresh` to get a new access token          |
| Invalid token signature          | Check `JWT_SECRET` matches between server instances    |
| bcrypt verification fails        | Ensure the password matches the original registration  |
| Middleware not firing            | Check layer ordering in the router setup               |
| CORS errors from browser         | Add tower-http CORS layer with allowed origins         |

## Keywords

JWT, bcrypt, authentication, authorization, RBAC, Axum middleware, access token, refresh token, password hashing, Bearer token, security, login, register, role-based access control, jsonwebtoken, claims, signature verification, session management

## Related Modules

Complete these before starting this project:
- **advanced/web_server** — HTTP server fundamentals with Axum
- **advanced/async_tokio** — Async runtime basics
- **intermediate/smart_pointers** — Arc for shared state in middleware
- **intermediate/traits** — Implementing `FromRequest` and `IntoResponse`
- **projects/task_manager_api** — Axum routing, handlers, middleware patterns
- **projects/rate_limiter** — Middleware-based request processing (concurrent)
