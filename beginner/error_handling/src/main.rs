//! # Error Handling in Rust
//!
//! Rust handles errors without exceptions. The two main types:
//!
//! - **`Result<T, E>`**: recoverable errors (file not found, parse failure)
//! - **`panic!`**: unrecoverable errors (out-of-bounds access)
//!
//! For real-world applications:
//! - **`thiserror`**: define custom error types in libraries
//! - **`anyhow`**: simple error handling in applications (with context)
//!
//! ## Patterns:
//!
//! ```text
//! Return type       | When to use
//! ------------------+-----------------------------------
//! Result<T, Error>  | Caller can handle the error
//! Option<T>         | Value might be absent (not an error)
//! T                 | Infallible operation
//! panic!()          | Bug / unrecoverable state
//! ```

use std::io;

use anyhow::{anyhow, Context, Result};
use thiserror::Error;

// ──────────────────────────────────────────────
// CUSTOM ERROR TYPES WITH thiserror
// ──────────────────────────────────────────────

/// Custom error type for a configuration parser library.
/// thiserror automatically derives the Display and Error traits.
#[derive(Error, Debug)]
enum ConfigError {
    #[error("file not found: {0}")]
    FileNotFound(String),

    #[error("invalid config syntax at line {line}: {message}")]
    SyntaxError { line: usize, message: String },

    #[error("missing required field: {0}")]
    MissingField(&'static str),

    #[error("unknown error")]
    Unknown,
}

/// Another custom error for a user service.
#[derive(Error, Debug)]
enum UserServiceError {
    #[error("user not found: {0}")]
    NotFound(u32),

    #[error("database error: {0}")]
    Database(#[from] io::Error),

    #[error("validation error: {0}")]
    Validation(String),
}

// ──────────────────────────────────────────────
// FUNCTIONS DEMONSTRATING ERROR HANDLING
// ──────────────────────────────────────────────

/// Parse a string to i32, returning a custom ConfigError on failure.
fn parse_config_value(key: &str, value: &str) -> Result<i32, ConfigError> {
    value.parse::<i32>().map_err(|_| ConfigError::SyntaxError {
        line: 1,
        message: format!("cannot parse '{value}' as integer for key '{key}'"),
    })
}

/// Read a file (simulated) and return its contents or an error.
fn read_config_file(path: &str) -> Result<String, ConfigError> {
    if path == "missing.toml" {
        Err(ConfigError::FileNotFound(path.to_string()))
    } else if path == "bad.toml" {
        Err(ConfigError::SyntaxError {
            line: 5,
            message: String::from("expected '=', found ':'"),
        })
    } else {
        Ok(String::from("key = \"value\"\nport = 8080"))
    }
}

/// Find a user in a database (simulated). Uses anyhow for
/// application-level errors.
fn find_user(id: u32) -> Result<String> {
    match id {
        1 => Ok(String::from("Alice")),
        2 => Ok(String::from("Bob")),
        _ => Err(anyhow!("User {id} not found")),
    }
}

/// Update a user's email (simulated). Demonstrates error chaining
/// with context.
fn update_email(user_id: u32, email: &str) -> Result<()> {
    let _user = find_user(user_id)
        .with_context(|| format!("Failed to find user {user_id} for email update"))?;

    if !email.contains('@') {
        return Err(anyhow!("Invalid email address: {email}"));
    }

    println!("Email updated for user {user_id}");
    Ok(())
}

/// Parse a number from a string with ? operator and error conversion.
fn parse_number(s: &str) -> Result<i32> {
    // The `?` operator automatically converts ParseIntError into anyhow::Error
    let n: i32 = s.parse()?;
    Ok(n)
}

/// Demonstrate combining multiple error types with the ? operator.
fn complex_operation(path: &str) -> Result<i32> {
    let content = read_config_file(path).map_err(|e| anyhow!("Failed to read config: {e}"))?;

    let line = content.lines().next().unwrap_or("");
    let value = parse_config_value("port", line)
        .map_err(|e| anyhow!("Failed to parse config: {e}"))?;

    Ok(value)
}

/// Demonstrate the difference between unwrap and expect.
fn risky_operation(should_fail: bool) -> Result<i32, ConfigError> {
    if should_fail {
        Err(ConfigError::Unknown)
    } else {
        Ok(42)
    }
}

fn main() -> Result<()> {
    println!("═══ Error Handling in Rust ═══");

    // ──────────────────────────────────────────────
    // 1. The ? Operator (Error Propagation)
    // ──────────────────────────────────────────────
    println!("\n─── The ? Operator ───");

    // ? propagates the error to the caller (in this case, main exits
    // with an error message if it fails).
    let parsed = parse_number("42")?;
    println!("Parsed: {parsed}");

    let result = parse_number("not_a_number");
    match result {
        Ok(n) => println!("Parsed: {n}"),
        Err(e) => println!("Parse error (handled gracefully): {e:#}"),
    }

    // ──────────────────────────────────────────────
    // 2. Converting Errors with ?
    // ──────────────────────────────────────────────
    println!("\n─── Error Conversion ───");

    let value = parse_config_value("timeout", "30")?;
    println!("Config value: {value}");

    let bad = parse_config_value("timeout", "abc");
    match bad {
        Ok(v) => println!("Bad: {v}"),
        Err(e) => println!("Config error (typed): {e}"),
    }

    // ──────────────────────────────────────────────
    // 3. Custom Error Types with thiserror
    // ──────────────────────────────────────────────
    println!("\n─── thiserror Custom Types ───");

    let good = read_config_file("good.toml")?;
    println!("Config loaded: {good:?}");

    let missing = read_config_file("missing.toml");
    match missing {
        Ok(c) => println!("Content: {c}"),
        Err(e) => println!("Expected error: {e}"),
    }

    let bad = read_config_file("bad.toml");
    match bad {
        Ok(c) => println!("Content: {c}"),
        Err(e) => println!("Expected error: {e}"),
    }

    // ──────────────────────────────────────────────
    // 4. Anyhow for Application-Level Errors
    // ──────────────────────────────────────────────
    println!("\n─── Anyhow for Applications ───");

    let user = find_user(1)?;
    println!("Found user: {user}");

    let missing_user = find_user(99);
    match missing_user {
        Ok(u) => println!("User: {u}"),
        Err(e) => println!("Expected error: {e:#}"),
    }

    // ──────────────────────────────────────────────
    // 5. Context with Anyhow
    // ──────────────────────────────────────────────
    println!("\n─── Context with Anyhow ───");

    let email_update = update_email(1, "alice@example.com");
    match email_update {
        Ok(()) => println!("Email update succeeded"),
        Err(e) => println!("Email update error: {e:#}"),
    }

    let bad_email = update_email(99, "bademail");
    match bad_email {
        Ok(()) => println!("Email update succeeded"),
        Err(e) => println!("Email update error (with context): {e:#}"),
    }

    // ──────────────────────────────────────────────
    // 6. thiserror vs anyhow
    // ──────────────────────────────────────────────
    println!("\n─── thiserror vs anyhow ───");
    println!("thiserror (library code):");
    println!("  - Derives Display + Error for custom types");
    println!("  - Callers can match on specific error variants");
    println!("  - Use in libraries where callers need to handle errors");
    println!();
    println!("anyhow (application code):");
    println!("  - Box<dyn Error> with backtrace and context");
    println!("  - Callers usually just log/display the error");
    println!("  - Use in binaries, CLIs, servers, integration tests");

    // ──────────────────────────────────────────────
    // 7. Panic vs Result
    // ──────────────────────────────────────────────
    println!("\n─── Panic vs Result ───");
    println!("Use Result (recoverable):");
    println!("  - File I/O, network, parsing, validation");
    println!("  - User input errors");
    println!("  - Expected failure modes");
    println!();
    println!("Use panic! (unrecoverable):");
    println!("  - Out-of-bounds access (programming bug)");
    println!("  - Invariant violations");
    println!("  - Unwrap only when you're SURE it can't fail");

    // ──────────────────────────────────────────────
    // 8. unwrap vs expect
    // ──────────────────────────────────────────────
    println!("\n─── unwrap vs expect ───");

    let ok_val = risky_operation(false).unwrap();
    println!("Unwrapped OK: {ok_val}");

    let ok_val2 = risky_operation(false).expect("this should always succeed");
    println!("Expected OK: {ok_val2}");

    // Uncomment to see the difference in error messages:
    // let _ = risky_operation(true).unwrap();
    // let _ = risky_operation(true).expect("custom message: risky op failed");

    println!("\n  unwrap: panics with default message");
    println!("  expect: panics with CUSTOM message (preferred)");
    println!("  expect is better—it tells you WHAT went wrong");

    // ──────────────────────────────────────────────
    // 9. Combining Multiple Error Types
    // ──────────────────────────────────────────────
    println!("\n─── Combining Multiple Error Types ───");

    let combined = complex_operation("good.toml");
    match combined {
        Ok(v) => println!("Complex op result: {v}"),
        Err(e) => println!("Complex op error: {e:#}"),
    }

    let combined_bad = complex_operation("missing.toml");
    match combined_bad {
        Ok(v) => println!("Complex op result: {v}"),
        Err(e) => println!("Complex op error: {e:#}"),
    }

    // ──────────────────────────────────────────────
    // 10. Error Handling Patterns
    // ──────────────────────────────────────────────
    println!("\n─── Patterns ───");

    // Pattern 1: Early return with ?
    fn load_config() -> Result<String> {
        let content = read_config_file("good.toml")?;
        Ok(content)
    }

    // Pattern 2: Match and handle
    match load_config() {
        Ok(config) => println!("Config loaded: {config:?}"),
        Err(e) => eprintln!("Failed to load config: {e}"),
    }

    // Pattern 3: with_context for rich errors
    fn read_user_data(id: u32) -> Result<String> {
        find_user(id).with_context(|| format!("reading user data for user {id}"))
    }

    match read_user_data(1) {
        Ok(data) => println!("User data: {data}"),
        Err(e) => println!("Rich error: {e:#}"),
    }

    // ──────────────────────────────────────────────
    // SUMMARY
    // ──────────────────────────────────────────────
    println!("\n═══ Summary ═══");
    println!("✓ Result<T, E>: recoverable errors");
    println!("✓ ? operator: propagate errors easily");
    println!("✓ thiserror: define library error types");
    println!("✓ anyhow: application-level errors with context");
    println!("✓ .context(): add context to any error");
    println!("✓ # in format string shows full error chain");
    println!("✓ Prefer expect over unwrap (gives context on panic)");
    println!("✓ Panic for bugs, Result for expected failures");

    Ok(()) // Main returns Result, so errors propagate here
}
