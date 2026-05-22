# Rust Testing

**File:** `src/main.rs`

## Why Testing in Rust?

Rust's type system eliminates entire categories of bugs (null pointer dereferences, use-after-free, data races), but it cannot catch **logic errors**. Testing fills this gap. Rust's built-in test framework integrates seamlessly with `cargo test` and requires no external dependencies.

---

## Unit Tests with `#[test]`

The simplest test is a function annotated with `#[test]`:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[test]
fn test_add() {
    assert_eq!(add(2, 2), 4);
    assert_ne!(add(2, 2), 5);
    assert!(add(2, 2) == 4, "optional failure message");
}
```

Run with:

```bash
cargo test
```

### Test Module Convention

Place unit tests in a `tests` module within the same file, using `#[cfg(test)]` to exclude them from release builds:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 2), 4);
    }
}
```

The `#[cfg(test)]` attribute ensures the module compiles **only when testing**.

---

## Assertion Macros

| Macro | Purpose | Panics If |
|---|---|---|
| `assert!(expr)` | Boolean condition is true | `expr` is `false` |
| `assert_eq!(a, b)` | Values are equal | `a != b` |
| `assert_ne!(a, b)` | Values are not equal | `a == b` |
| `debug_assert!(expr)` | Same as `assert!` but disabled in release | `expr` is `false` (debug only) |

All accept an optional custom message: `assert_eq!(a, b, "a = {a}, b = {b}")`.

---

## `#[should_panic]`

Test that a function correctly panics:

```rust
#[test]
#[should_panic(expected = "index out of bounds")]
fn test_out_of_bounds() {
    let v = vec![1, 2, 3];
    v[10]; // should panic
}
```

The `expected` parameter is optional. When provided, it checks that the panic message **contains** the given string.

---

## `#[ignore]`

Skip slow or broken tests:

```rust
#[test]
#[ignore = "reason: requires network access"]
fn test_api_call() {
    // ...
}
```

Run ignored tests specifically:

```bash
cargo test -- --ignored
# or run all tests including ignored:
cargo test -- --include-ignored
```

---

## Integration Tests in `tests/`

Integration tests live in the `tests/` directory at the crate root. Each file in `tests/` is compiled as a **separate crate**:

```
my_crate/
├── src/
│   └── lib.rs
└── tests/
    ├── integration_test.rs
    └── another_test.rs
```

```rust
// tests/integration_test.rs
// Note: no #[cfg(test)] — cargo knows to compile this only for tests
use my_crate::add;

#[test]
fn test_add_integration() {
    assert_eq!(add(2, 2), 4);
}
```

Integration tests can only test the **public API** of your library crate. To share common test setup across integration tests, use a module:

```rust
// tests/common/mod.rs
pub fn setup() {
    // shared setup code
}

// tests/integration_test.rs
mod common;

#[test]
fn test_with_setup() {
    common::setup();
    // ...
}
```

---

## Doc Tests

Examples in documentation comments are **automatically tested**:

```rust
/// Adds two numbers.
///
/// # Examples
///
/// ```
/// use my_crate::add;
/// assert_eq!(add(2, 2), 4);
/// ```
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

Doc tests ensure your examples stay correct as the code evolves. They also serve as executable documentation for users.

### Hiding Lines from Doc Tests

```rust
/// ```
/// # // This line is hidden from docs but executed
/// # fn hidden_helper() {}
/// let visible = 42;
/// ```
```

### Failing Doc Tests

```rust
/// ```should_panic
/// assert!(false); // doc test expects a panic
/// ```
```

---

## Test Organization

| Level | Location | Scope | What to Test |
|---|---|---|---|
| **Unit** | `src/*.rs` under `#[cfg(test)] mod tests` | Single function/module | Edge cases, error paths, internal invariants |
| **Integration** | `tests/*.rs` | Public API across modules | End-to-end workflows |
| **Doc** | Documentation comments | Public API examples | Examples stay correct |

```
src/
├── lib.rs            # library root
├── math.rs           # unit tests inline
│   └── mod tests { ... }
└── parser.rs         # unit tests inline
    └── mod tests { ... }
tests/
├── integration.rs    # end-to-end tests
└── benchmarks/       # (if using nightly benchmarks)
```

---

## Cargo Test Commands

```bash
# Run all tests
cargo test

# Run tests for a specific package
cargo test -p intermediate-exercises

# Run tests matching a name pattern
cargo test test_add
cargo test -- add       # all tests containing "add"

# Run a specific test
cargo test test_add::test_basic

# Run only integration tests
cargo test --test integration_test

# Run only doc tests
cargo test --doc

# Run tests with output
cargo test -- --nocapture

# Run tests with a specific number of threads
cargo test -- --test-threads=4

# Run tests in release mode (slower compile, faster execution)
cargo test --release

# Show full test output
cargo test -- --show-output
```

---

## Property-Based Testing

Rust's standard library provides **example-based testing** (asserting specific inputs yield specific outputs). **Property-based testing** makes assertions about **general properties** that should hold for all inputs.

```toml
# Cargo.toml
[dev-dependencies]
proptest = "1"
```

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_reverse_reversal(xs: Vec<i32>) {
        let rev_twice: Vec<i32> = xs.clone().into_iter().rev().rev().collect();
        assert_eq!(xs, rev_twice); // property: double reverse is identity
    }

    #[test]
    fn test_sort_ascending(mut xs: Vec<i32>) {
        xs.sort();
        for i in 0..xs.len().saturating_sub(1) {
            assert!(xs[i] <= xs[i + 1]); // property: sorted results are non-decreasing
        }
    }
}
```

Property-based testing will generate hundreds of random inputs to find edge cases you never thought of.

---

## Running

```bash
cargo run -p intermediate-testing
```

To run the test suite:

```bash
cargo test -p intermediate-testing
```
