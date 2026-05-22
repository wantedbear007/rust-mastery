# Intermediate Exercises

**Package:** `intermediate-exercises` (defined in `Cargo.toml` with `description = "Intermediate exercises collection with tests"`)

## Overview

The exercises module contains a collection of hands-on programming challenges designed to reinforce the concepts covered in the intermediate Rust modules: closures, iterators, lifetimes, smart pointers, macros, unsafe Rust, FFI, and testing.

Each exercise is a self-contained function or module with **tests** that verify correctness. Your goal is to implement the function bodies so that all tests pass.

---

## How to Run Tests

Run the full test suite for this package:

```bash
cargo test -p intermediate-exercises
```

Run a specific test by name:

```bash
cargo test -p intermediate-exercises -- test_name_here
```

Run only tests that match a pattern:

```bash
cargo test -p intermediate-exercises -- iterator
```

Run tests with output (for `println!` debugging):

```bash
cargo test -p intermediate-exercises -- --nocapture
```

---

## Exercise Structure

Exercises follow a consistent pattern:

```rust
/// Brief description of what to implement.
///
/// # Example
/// ```
/// assert_eq!(exercise_name(42), expected_result);
/// ```
pub fn exercise_name(input: SomeType) -> OutputType {
    todo!() // ← Your implementation goes here
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_case() {
        assert_eq!(exercise_name(...), ...);
    }

    #[test]
    fn test_edge_case() {
        // Tests for boundaries, empty inputs, etc.
    }
}
```

### File Organization

```
exercises/src/
├── main.rs           # Binary entry point (can be used for manual testing)
├── lib.rs            # Library root that re-exports exercise modules
├── closures.rs       # Exercises on closures (Fn, FnMut, FnOnce)
├── iterators.rs      # Exercises on custom iterators and adapter patterns
├── lifetimes.rs      # Exercises on lifetime annotations and struct lifetimes
├── smart_pointers.rs # Exercises on Box, Rc, RefCell, etc.
├── macros.rs         # Exercises on declarative macros
├── unsafe_rust.rs    # Exercises on unsafe code
├── ffi.rs            # Exercises on FFI bindings
└── testing.rs        # Meta-exercises on test organization
```

---

## Solutions Guide

The solutions are available in the `solutions/` directory (one file per exercise module). Each solution file mirrors the exercise file exactly but with the implementations filled in.

### How to Use Solutions

1. **Attempt the exercise first** — struggle with the problem for at least 10–15 minutes.
2. **Check the solution** — compare your approach. Is it simpler? More idiomatic?
3. **Understand, don't copy** — read the solution, close it, and re-implement from memory.
4. **Ask "why?"** — why did the solution use `Box<dyn Fn>` instead of generics? Why that lifetime annotation?

---

## Learning Outcomes

After completing these exercises, you should be able to:

| Skill | Description |
|---|---|
| **Closure fluency** | Write closures that capture by reference, mutable reference, or move. Use closures with `map`, `filter`, `and_then`. |
| **Custom iterators** | Implement `Iterator` for custom types. Write lazy iterator adapters. |
| **Lifetime annotation** | Annotate lifetimes in function signatures and struct definitions. Understand elision rules. |
| **Smart pointer selection** | Choose correctly between `Box`, `Rc`, `Arc`, `RefCell`, `Cell`, `Mutex`. Explain tradeoffs. |
| **Declarative macros** | Write `macro_rules!` macros with complex patterns and repetition. |
| **Safe unsafe** | Identify when `unsafe` is necessary. Write sound unsafe code with proper invariants. |
| **Foreign Function Interface** | Write `extern` blocks and safe wrappers around C functions. |
| **Comprehensive testing** | Organize unit tests, integration tests, and doc tests. |

---

## Prerequisites

Before attempting these exercises, you should be comfortable with:

- Ownership, borrowing, and slices
- Basic generics and trait bounds
- Pattern matching and enums
- Standard collections (`Vec`, `HashMap`, `Option`, `Result`)

---

## Further Practice Suggestions

1. **Advent of Code** (adventofcode.com) — daily programming puzzles that heavily exercise iterators, closures, and pattern matching.
2. **Rustlings** (github.com/rust-lang/rustlings) — small exercises covering the full Rust language spectrum.
3. **Exercism Rust Track** (exercism.org/tracks/rust) — mentor-reviewed exercises with a focus on idiomatic Rust.
4. **Build a Mini-Project**: Apply the concepts from this module in a small real-world project. Examples:
   - A CLI calculator using closures for operations
   - A JSON diff tool using iterators and recursion
   - A thread-safe cache using `Arc<Mutex<HashMap>>`
5. **Write More Tests**: Extend each exercise with property-based tests using the `proptest` crate.
6. **Code Review**: Take a solution you wrote and review it for:
   - Unnecessary allocations (`clone()` calls that could be avoided)
   - Overly restrictive trait bounds (using `Fn` when `FnOnce` suffices)
   - Missing edge cases (empty collections, `None` values)

---

## Running

```bash
cargo run -p intermediate-exercises
```
