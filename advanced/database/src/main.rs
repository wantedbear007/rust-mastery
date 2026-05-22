// ============================================================================
// Rust Database: SQLite with sqlx, Connection Pooling, Async Queries
// ============================================================================
//
// This module demonstrates a complete SQLite-backed application using sqlx.
// sqlx is an async, pure-Rust SQL library with compile-time query checking.
//
// Architecture:
//
//   ┌──────────────┐
//   │   App Code    │
//   ├──────────────┤
//   │   Repository  │  ← Business logic, error handling with anyhow
//   ├──────────────┤
//   │   SqlitePool  │  ← Connection pool (sqlx)
//   ├──────────────┤
//   │    SQLite     │  ← Database file on disk
//   └──────────────┘
//
// Key concepts demonstrated:
// - Connection pooling (SqlitePool)
// - Migrations (creating tables)
// - CRUD operations (Create, Read, Update, Delete)
// - Serde serialization/deserialization
// - Error handling with anyhow
// - Transactions (commit and rollback)
// - Tracing for observability

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};
use sqlx::Row;
use tracing::{info, instrument, warn};

// ═══════════════════════════════════════════════════════════════════════════
// Data Models
// ═══════════════════════════════════════════════════════════════════════════

/// Represents a user in our application.
/// Derive Serialize + Deserialize for JSON serialization.
/// Derive Debug for logging/display.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct User {
    id: i64,
    name: String,
    email: String,
    #[serde(default)]
    age: Option<i32>,
    #[serde(default)]
    active: bool,
    created_at: String, // ISO 8601 timestamp
}

/// Used for creating a new user (without id/timestamps).
#[derive(Debug, Serialize, Deserialize)]
struct CreateUserRequest {
    name: String,
    email: String,
    age: Option<i32>,
}

/// Used for updating an existing user.
#[derive(Debug, Serialize, Deserialize)]
struct UpdateUserRequest {
    name: Option<String>,
    email: Option<String>,
    age: Option<Option<i32>>, // None = don't update, Some(None) = set to null
}

// ═══════════════════════════════════════════════════════════════════════════
// Database Setup: Pool Creation and Migrations
// ═══════════════════════════════════════════════════════════════════════════

/// Creates a connection pool to the SQLite database.
///
/// SqlitePool manages a pool of connections instead of opening/closing
/// a connection for each operation. This is crucial for performance.
///
/// For SQLite, the pool typically has a single connection because SQLite
/// is single-writer. For PostgreSQL/MySQL, you'd use multiple connections.
async fn create_pool(database_url: &str) -> Result<SqlitePool> {
    info!("Creating SQLite pool: {database_url}");

    let pool = SqlitePoolOptions::new()
        .max_connections(1) // SQLite is single-writer
        .connect(database_url)
        .await
        .context("Failed to create SQLite connection pool")?;

    info!("SQLite pool created successfully");
    Ok(pool)
}

/// Runs database migrations - creates tables if they don't exist.
///
/// In production, you'd use sqlx::migrate!() with migration files.
/// Here we inline the SQL for simplicity.
#[instrument(skip(pool))]
async fn run_migrations(pool: &SqlitePool) -> Result<()> {
    info!("Running database migrations...");

    // Create the users table with all required columns.
    let migration_sql = "
        CREATE TABLE IF NOT EXISTS users (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            name        TEXT NOT NULL,
            email       TEXT NOT NULL UNIQUE,
            age         INTEGER,
            active      BOOLEAN NOT NULL DEFAULT 1,
            created_at  TEXT NOT NULL DEFAULT (datetime('now'))
        );

        -- Create an index on email for faster lookups.
        CREATE INDEX IF NOT EXISTS idx_users_email ON users(email);
    ";

    sqlx::query(migration_sql)
        .execute(pool)
        .await
        .context("Failed to run migrations")?;

    info!("Migrations completed successfully");
    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════
// CRUD Operations
// ═══════════════════════════════════════════════════════════════════════════

/// Inserts a new user into the database.
/// Returns the newly created User with its generated id and timestamp.
#[instrument(skip(pool))]
async fn create_user(pool: &SqlitePool, req: &CreateUserRequest) -> Result<User> {
    info!("Creating user: {} <{}>", req.name, req.email);

    // sqlx::query!() would provide compile-time checking, but requires
    // a DATABASE_URL env var at compile time. We use query()/query_as()
    // for runtime SQL.
    let result = sqlx::query(
        "INSERT INTO users (name, email, age) VALUES (?, ?, ?) RETURNING id, name, email, age, active, created_at"
    )
        .bind(&req.name)
        .bind(&req.email)
        .bind(req.age)
        .fetch_one(pool)
        .await
        .context("Failed to insert user")?;

    let user = User {
        id: result.get("id"),
        name: result.get("name"),
        email: result.get("email"),
        age: result.get("age"),
        active: result.get("active"),
        created_at: result.get("created_at"),
    };

    info!("Created user: id={}", user.id);
    Ok(user)
}

/// Retrieves a single user by their id.
/// Returns None if the user doesn't exist.
#[instrument(skip(pool))]
async fn get_user(pool: &SqlitePool, user_id: i64) -> Result<Option<User>> {
    info!("Fetching user by id: {user_id}");

    let result = sqlx::query(
        "SELECT id, name, email, age, active, created_at FROM users WHERE id = ?",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await
    .context("Failed to fetch user")?;

    match result {
        Some(row) => {
            let user = User {
                id: row.get("id"),
                name: row.get("name"),
                email: row.get("email"),
                age: row.get("age"),
                active: row.get("active"),
                created_at: row.get("created_at"),
            };
            info!("Found user: {} <{}>", user.name, user.email);
            Ok(Some(user))
        }
        None => {
            warn!("User not found: id={user_id}");
            Ok(None)
        }
    }
}

/// Lists all users in the database.
#[instrument(skip(pool))]
async fn list_users(pool: &SqlitePool) -> Result<Vec<User>> {
    info!("Listing all users");

    let rows = sqlx::query(
        "SELECT id, name, email, age, active, created_at FROM users ORDER BY id",
    )
    .fetch_all(pool)
    .await
    .context("Failed to list users")?;

    let users: Vec<User> = rows
        .iter()
        .map(|row| User {
            id: row.get("id"),
            name: row.get("name"),
            email: row.get("email"),
            age: row.get("age"),
            active: row.get("active"),
            created_at: row.get("created_at"),
        })
        .collect();

    info!("Found {} users", users.len());
    Ok(users)
}

/// Updates an existing user.
/// Returns the updated User, or None if the user wasn't found.
/// Uses COALESCE to conditionally apply updates.
#[instrument(skip(pool))]
async fn update_user(pool: &SqlitePool, user_id: i64, req: &UpdateUserRequest) -> Result<Option<User>> {
    info!("Updating user: id={user_id}");

    // For simplicity, we always update ALL fields using COALESCE:
    // If the new value is NULL (not requested), keep the old value.
    let result = sqlx::query(
        "UPDATE users SET
            name = COALESCE(?, name),
            email = COALESCE(?, email),
            age = COALESCE(?, age)
         WHERE id = ?
         RETURNING id, name, email, age, active, created_at"
    )
        .bind(&req.name)   // None → SQL NULL → COALESCE keeps old
        .bind(&req.email)  // None → SQL NULL → COALESCE keeps old
        .bind(req.age.unwrap_or(None)) // None → SQL NULL → COALESCE keeps old
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .context("Failed to update user")?;

    match result {
        Some(row) => {
            let user = User {
                id: row.get("id"),
                name: row.get("name"),
                email: row.get("email"),
                age: row.get("age"),
                active: row.get("active"),
                created_at: row.get("created_at"),
            };
            info!("Updated user: id={}", user.id);
            Ok(Some(user))
        }
        None => {
            warn!("User not found for update: id={user_id}");
            Ok(None)
        }
    }
}

/// Deletes a user by id.
/// Returns true if a user was deleted, false if not found.
#[instrument(skip(pool))]
async fn delete_user(pool: &SqlitePool, user_id: i64) -> Result<bool> {
    info!("Deleting user: id={user_id}");

    let result = sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(user_id)
        .execute(pool)
        .await
        .context("Failed to delete user")?;

    let deleted = result.rows_affected() > 0;
    if deleted {
        info!("Deleted user: id={user_id}");
    } else {
        warn!("User not found for deletion: id={user_id}");
    }

    Ok(deleted)
}

// ═══════════════════════════════════════════════════════════════════════════
// Serde Serialization
// ═══════════════════════════════════════════════════════════════════════════

/// Converts a User to pretty-printed JSON.
fn user_to_json(user: &User) -> Result<String> {
    serde_json::to_string_pretty(user).context("Failed to serialize user to JSON")
}

/// Converts a list of Users to pretty-printed JSON.
fn users_to_json(users: &[User]) -> Result<String> {
    serde_json::to_string_pretty(users).context("Failed to serialize users to JSON")
}

/// Parses a CreateUserRequest from JSON.
fn create_request_from_json(json: &str) -> Result<CreateUserRequest> {
    serde_json::from_str(json).context("Failed to parse create request JSON")
}

// ═══════════════════════════════════════════════════════════════════════════
// Transactions: Commit and Rollback
// ═══════════════════════════════════════════════════════════════════════════
// Transactions group multiple operations into a single atomic unit.
// Either ALL operations succeed (commit) or NONE do (rollback).

#[instrument(skip(pool))]
async fn demonstrate_transactions(pool: &SqlitePool) -> Result<()> {
    println!();
    println!("═══ Transactions ═══");

    // --- Successful transaction (commit) ---
    println!("  Successful transaction (commit):");
    let mut tx = pool.begin().await.context("Failed to begin transaction")?;

    // Insert two users in the same transaction.
    sqlx::query("INSERT INTO users (name, email) VALUES (?, ?)")
        .bind("Transactional Alice")
        .bind("alice@tx.com")
        .execute(&mut *tx)
        .await
        .context("Failed to insert Alice in transaction")?;

    sqlx::query("INSERT INTO users (name, email) VALUES (?, ?)")
        .bind("Transactional Bob")
        .bind("bob@tx.com")
        .execute(&mut *tx)
        .await
        .context("Failed to insert Bob in transaction")?;

    // Commit: both inserts are applied atomically.
    tx.commit().await.context("Failed to commit transaction")?;
    println!("  ✅ Transaction committed - both users created.");

    // --- Failed transaction (rollback) ---
    println!("  Failed transaction (rollback):");
    let mut tx = pool.begin().await.context("Failed to begin transaction")?;

    // Insert a user...
    sqlx::query("INSERT INTO users (name, email) VALUES (?, ?)")
        .bind("Rollback Charlie")
        .bind("charlie@rollback.com")
        .execute(&mut *tx)
        .await
        .context("Failed to insert Charlie")?;

    // Now try to insert a DUPLICATE email (email column has UNIQUE constraint).
    let duplicate_result = sqlx::query("INSERT INTO users (name, email) VALUES (?, ?)")
        .bind("Duplicate David")
        .bind("alice@tx.com") // Already exists - will fail!
        .execute(&mut *tx)
        .await;

    match duplicate_result {
        Ok(_) => {
            println!("  Unexpected: Duplicate insert succeeded");
            tx.commit().await?;
        }
        Err(e) => {
            println!("  ❌ Insert failed (expected): {e}");
            // Rollback: the Charlie insert is also undone.
            tx.rollback().await.context("Failed to rollback transaction")?;
            println!("  ✅ Transaction rolled back - Charlie insert was undone.");
        }
    }

    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════
// Main: Put Everything Together
// ═══════════════════════════════════════════════════════════════════════════

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    println!("═══ Rust Database: SQLite with sqlx ═══");
    println!("Demonstrates complete CRUD, serde, transactions, and error handling.");
    println!();

    // Use an in-memory database for this demonstration.
    // Change to "sqlite:app.db?mode=rwc" for a file-backed database.
    let database_url = "sqlite::memory:";

    // Create the connection pool.
    let pool = create_pool(database_url).await?;
    run_migrations(&pool).await?;

    // ── CREATE users ──
    println!("═══ CREATE ═══");
    let alice = create_user(
        &pool,
        &CreateUserRequest {
            name: "Alice Johnson".into(),
            email: "alice@example.com".into(),
            age: Some(30),
        },
    )
    .await?;
    print_user("Created", &alice);

    let bob = create_user(
        &pool,
        &CreateUserRequest {
            name: "Bob Smith".into(),
            email: "bob@example.com".into(),
            age: None,
        },
    )
    .await?;
    print_user("Created", &bob);

    // ── READ (single) ──
    println!();
    println!("═══ READ (single) ═══");
    match get_user(&pool, alice.id).await? {
        Some(user) => print_user("Fetched", &user),
        None => println!("User not found"),
    }

    // Try fetching a non-existent user.
    match get_user(&pool, 9999).await? {
        Some(_) => println!("Unexpected: found user 9999"),
        None => println!("get_user(9999): Not found (expected)"),
    }

    // ── READ (list) ──
    println!();
    println!("═══ READ (list) ═══");
    let users = list_users(&pool).await?;
    println!("{}", users_to_json(&users)?);

    // ── UPDATE ──
    println!();
    println!("═══ UPDATE ═══");
    let updated = update_user(
        &pool,
        alice.id,
        &UpdateUserRequest {
            name: Some("Alice Johnson-UPDATED".into()),
            email: None,
            age: Some(Some(31)),
        },
    )
    .await?;
    if let Some(user) = updated {
        print_user("Updated", &user);
    }

    // ── DELETE ──
    println!();
    println!("═══ DELETE ═══");
    let deleted = delete_user(&pool, bob.id).await?;
    println!("  Deleted Bob: {deleted}");
    // Verify Bob is gone.
    match get_user(&pool, bob.id).await? {
        Some(_) => println!("  Unexpected: Bob still exists"),
        None => println!("  Verified: Bob is gone"),
    }

    // ── Transactions ──
    demonstrate_transactions(&pool).await?;

    // ── Serde demonstration ──
    println!();
    println!("═══ Serde Serialization ═══");
    let json_str = r#"{"name":"Serde User","email":"serde@example.com","age":25}"#;
    let req: CreateUserRequest = create_request_from_json(json_str)?;
    println!("  Parsed from JSON: {req:?}");
    let user = create_user(&pool, &req).await?;
    println!("  User as JSON:\n{}", user_to_json(&user)?);

    // Final list.
    println!();
    println!("═══ Final User List ═══");
    let final_users = list_users(&pool).await?;
    println!("{}", users_to_json(&final_users)?);

    println!();
    println!("═══ Summary ═══");
    println!("✓ SqlitePool: connection pooling for efficient DB access");
    println!("✓ Migrations: CREATE TABLE IF NOT EXISTS pattern");
    println!("✓ CRUD: Insert, Select, Update, Delete with parameterized queries");
    println!("✓ Serde: Serialize/Deserialize for JSON interchange");
    println!("✓ Anyhow: Context-rich error handling");
    println!("✓ Tracing: Instrumented operations for observability");
    println!("✓ Transactions: Atomic commit and rollback");

    Ok(())
}

fn print_user(label: &str, user: &User) {
    println!("  {label}: id={}, name={}, email={}, age={:?}, active={}",
             user.id, user.name, user.email, user.age, user.active);
}
