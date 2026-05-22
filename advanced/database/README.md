# Database Access in Rust

## Module Overview

This module covers database access in Rust using `sqlx`, an async, pure-Rust SQL crate with compile-time query checking. You'll learn connection pooling, migrations, parameterized queries, and working with PostgreSQL/MySQL/SQLite. Rust's type system makes it particularly well-suited for safe database access — preventing SQL injection at compile time and ensuring type-correct results.

## Theory

### The Database Access Layer

Production applications need more than just raw SQL execution. A robust database layer includes:

1. **Connection Pooling** — Reuse connections instead of opening a new TCP connection for each query
2. **Migration Management** — Version-controlled schema changes
3. **Query Parameterization** — Safe interpolation of user input (prevent SQL injection)
4. **Type Mapping** — Automatic conversion between SQL types and Rust types
5. **Transaction Support** — ACID-compliant atomic operations
6. **Error Handling** — Retry logic, connection recovery

### sqlx: Compile-Time Checked Queries

`sqlx` is unique in that it can connect to a running database at compile time to verify your SQL queries are valid:

```rust
use sqlx::FromRow;

#[derive(FromRow)]
struct User {
    id: i32,
    name: String,
    email: String,
}

async fn get_user(pool: &sqlx::Pool<sqlx::Sqlite>, user_id: i32) -> Result<User, sqlx::Error> {
    let user = sqlx::query_as::<_, User>(
        "SELECT id, name, email FROM users WHERE id = ?"
    )
    .bind(user_id)
    .fetch_one(pool)
    .await?;
    Ok(user)
}
```

With the `"postgres"` feature and a database URL at compile time, `sqlx` checks that the query is syntactically valid and that types match.

### Connection Pooling

Creating a new database connection for every request is expensive. Connection pools maintain a set of open connections that are reused:

```rust
use sqlx::sqlite::SqlitePoolOptions;

let pool = SqlitePoolOptions::new()
    .max_connections(10)
    .connect("sqlite://database.db?mode=rwc")
    .await?;

// The pool is cheap to clone — it's an Arc internally
// Use it throughout your application
```

### Migrations

Track schema changes over time. `sqlx` supports running migrations at startup:

```rust
// Run pending migrations from a "migrations" directory
sqlx::migrate!("./migrations").run(&pool).await?;
```

Migration files look like `20240101000000_create_users.sql` and contain standard SQL DDL statements.

### Transactions

For operations that must be atomic:

```rust
let mut tx = pool.begin().await?;

sqlx::query("UPDATE accounts SET balance = balance - 100 WHERE id = ?")
    .bind(from_id)
    .execute(&mut *tx)
    .await?;

sqlx::query("UPDATE accounts SET balance = balance + 100 WHERE id = ?")
    .bind(to_id)
    .execute(&mut *tx)
    .await?;

tx.commit().await?; // or tx.rollback().await? to abort
```

### Type Safety with Serde

Combine `sqlx` with `serde` for seamless serialization:

```rust
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
struct Product {
    id: i32,
    name: String,
    price: f64,
    tags: Option<String>, // nullable column
}

// Query returns strongly-typed results
let products: Vec<Product> = sqlx::query_as(
    "SELECT id, name, price, tags FROM products WHERE price < ?"
)
.bind(100.0)
.fetch_all(&pool)
.await?;

// Serialize directly to JSON
let json = serde_json::to_string(&products)?;
```

## Common Mistakes

1. **Not using parameterized queries** — String interpolation of user input leads to SQL injection. Always use `?` or `$1` placeholders with `bind()`.
2. **Holding transactions open too long** — This blocks other writers and can cause deadlocks. Keep transactions short.
3. **Forgetting to call `.await`** — `sqlx` queries are lazy. They return a future that must be awaited.
4. **Connection pool exhaustion** — If you have more concurrent requests than `max_connections`, queries will queue up. Monitor pool usage.
5. **Not handling disconnection gracefully** — Pools retry internally, but transient failures should be handled at the application level.

## Related Modules

- **serialization** — Serde integration with database results
- **async_tokio** — Async runtime that database operations run on
- **web_server** — Web servers that serve database-backed APIs
- **exercises** — Practical database exercise problems

## Learning Outcomes

- Use `sqlx` for async database access
- Configure connection pools with appropriate limits
- Write and run database migrations
- Execute parameterized queries safely
- Use transactions for atomic operations
- Map SQL rows to Rust structs with `FromRow`

## Interview Questions

1. How does `sqlx` verify SQL queries at compile time?
2. What is a connection pool and why is it important?
3. How do you prevent SQL injection in Rust?
4. What is the difference between `fetch_one`, `fetch_optional`, and `fetch_all`?
5. How do you handle transactions in sqlx?
6. What happens when a connection pool is exhausted?
7. How would you model a many-to-many relationship with `sqlx`?

## Keywords

`sqlx`, `PostgreSQL`, `SQLite`, `MySQL`, `connection pool`, `migration`, `sqlx::query`, `query_as`, `FromRow`, `transaction`, `commit`, `rollback`, `bind`, `parameterized query`, `SQL injection`, `compile-time checked SQL`, `serde`, `database`, `CRUD`
