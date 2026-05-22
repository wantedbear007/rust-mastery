# Variables and Mutability

**File: `src/main.rs`** | Run: `cargo run -p beginner-variables`

## Learning Objectives

- Understand Rust's immutable-by-default philosophy
- Use `let` bindings and the `mut` keyword
- Master shadowing (and how it differs from mutation)
- Define and use constants
- Understand type annotations and type inference
- Learn scoping rules and how variables are dropped
- Follow Rust naming conventions

## Key Concepts

### Immutability by Default

In Rust, variables are immutable by default:

```rust
let x = 5;
x = 6; // ❌ Compile error!
```

This is a deliberate design choice that prevents unintended mutations and makes code easier to reason about.

### Mutable Bindings

Add `mut` to make a variable mutable:

```rust
let mut y = 10;
y = 20; // ✅ OK
```

### Shadowing

Shadowing creates a **new** binding with the same name, potentially changing the type:

```rust
let x = "hello";
let x = x.len(); // x changed from &str to usize
```

This is different from `mut` because:
1. A new variable is created (the old one is hidden)
2. The type can change
3. The variable goes out of scope at the end of its block

### Constants

```rust
const MAX_POINTS: u32 = 100_000;
```

- Always immutable
- Must have a type annotation
- Can be declared in any scope
- Inlined at compile time (no fixed memory address)
- Convention: `SCREAMING_SNAKE_CASE`

### Type Inference

Rust infers types from context:

```rust
let x = 42;      // i32 (default integer type)
let y = 3.14;    // f64 (default float type)
let z = true;    // bool
```

## Memory Layout

```
Stack frame for main():
+----------------------------+--------+----------+
| Variable                   | Value  | Address  |
+----------------------------+--------+----------+
| x (i32, immutable)         | 5      | 0x7ffe.. |
| y (i32, mutable)           | 10     | 0x7ffe.. |
| shadowed: x (first, &str)  | ptr    | (heap)   |
| shadowed: x (second, usize)| 5      | 0x7ffe.. |
| MAX_POINTS (const, i32)    | 100000 | inlined  |
+----------------------------+--------+----------+
```

## Exercises

1. Declare an immutable variable `name` with your name, then try to reassign it. What happens?
2. Create a mutable counter, increment it 3 times using `+=`.
3. Demonstrate shadowing by converting a string to its length.
4. Declare a constant for the speed of light (299_792_458 m/s).
5. Create a variable in an inner scope and observe it's gone after the block ends.

## Common Pitfalls

- ❌ Trying to mutate an immutable variable
- ❌ Forgetting that shadowing creates a new variable (old one is hidden, not modified)
- ❌ Using `const` without a type annotation
- ❌ Confusing `mut` with shadowing (they serve different purposes)
- ✅ Prefer immutable by default; only use `mut` when mutation is needed
