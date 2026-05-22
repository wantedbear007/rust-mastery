# Error Handling

**File: `src/main.rs`** | Run: `cargo run -p beginner-error-handling`

## Learning Objectives

- Use `Result<T, E>` for recoverable errors
- Propagate errors with the `?` operator
- Define custom error types with `thiserror`
- Handle application-level errors with `anyhow`
- Add context to errors with `.context()`
- Understand when to use `panic!` vs `Result`
- Use `unwrap` vs `expect`
- Combine multiple error types

## Error Handling Patterns

| Pattern              | When to Use                             |
|----------------------|-----------------------------------------|
| `Result<T, E>`       | Expected failure modes                  |
| `Option<T>`          | Absence of value (not an error)         |
| `panic!()`           | Bugs, unrecoverable states              |
| `unwrap()`           | Prototyping, when you're sure it's OK   |
| `expect("msg")`      | Like unwrap but with context on failure |
| `?` operator         | Propagate errors to caller              |
| `anyhow::Result<T>`  | Application-level error handling        |
| `thiserror::Error`   | Library error types                     |

## thiserror vs anyhow

```
┌─────────────────────────────────────────────┐
│           thiserror (library code)           │
│  - Derives Display + Error                   │
│  - Callers can match on specific variants    │
│  - Precise, typed error handling             │
│  - Example: parse errors, validation errors  │
└─────────────────────────────────────────────┘
┌─────────────────────────────────────────────┐
│           anyhow (application code)          │
│  - Box<dyn Error> + backtrace + context      │
│  - Callers usually just log/display          │
│  - Flexible, easy error chaining             │
│  - Example: CLI apps, servers, scripts       │
└─────────────────────────────────────────────┘
```

## The ? Operator

```rust
fn read_config(path: &str) -> Result<String, io::Error> {
    let mut file = File::open(path)?;  // error propagates
    let mut content = String::new();
    file.read_to_string(&mut content)?; // error propagates
    Ok(content)
}
```

## Adding Context

```rust
use anyhow::{Context, Result};

fn find_user(id: u32) -> Result<User> {
    db.query_user(id)
        .with_context(|| format!("Failed to query user {id}"))?
        .ok_or_else(|| anyhow!("User {id} not found"))
}
```

## Common Pitfalls

- ❌ Using `unwrap()` in production code (panics without context)
- ❌ Swallowing errors with `let _ = ...` (ignores the error)
- ❌ Using `anyhow` in libraries (prevents callers from matching errors)
- ❌ Using `thiserror` in applications (unnecessary boilerplate)
- ❌ Not using `?` when you should propagate instead of handling inline
- ✅ Use `expect("context message")` instead of `unwrap()`