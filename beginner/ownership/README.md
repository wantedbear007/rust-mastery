# Ownership

**File: `src/main.rs`** | Run: `cargo run -p beginner-ownership`

## Learning Objectives

- Understand Rust's three ownership rules
- Differentiate stack vs heap memory
- Master move semantics and why the old variable is invalidated
- Use `clone()` for deep copying
- Identify Copy types (stack-only)
- Pass ownership to and from functions
- Understand when `drop()` is called

## The Three Rules of Ownership

1. **Each value has exactly one owner.**
2. **There can only be one owner at a time.**
3. **When the owner goes out of scope, the value is dropped.**

## Memory Layout

### Stack vs Heap

```
Stack (fixed size):           Heap (dynamic):
+----------------+           +------------------+
| i32: 42        |           | String contents  |
| f64: 3.14      |           | "Hello, world!"  |
| String:        |           +------------------+
|   ptr ─────────┼──────────►
|   len: 13      |
|   cap: 13      |
+----------------+
```

### Move Semantics

```
Before move:                  After move:
s1: [ptr]──►["hello"]         s1: INVALID
s2: [uninit]                  s2: [ptr]──►["hello"]
```

The data is NOT copied; only the stack pointer is moved. The old variable is invalidated to prevent double-free.

### Clone (Deep Copy)

```
s1: [ptr]──►["hello"]
s2: [ptr]──►["hello"]  (independent allocation)
```

Both `s1` and `s2` have their own heap allocations. This is expensive but gives true independence.

## Copy Types

Types that are stored entirely on the stack implement the `Copy` trait:

- Integers: `i32`, `u32`, `i64`, etc.
- Booleans: `bool`
- Floats: `f64`, `f32`
- Characters: `char`
- Tuples of Copy types: `(i32, bool)`

These are always copied, never moved:

```rust
let a = 42;
let b = a;     // a is COPIED, not moved
println!("{a}"); // ✅ Both are valid
```

## Real-World Analogy: Library Book

- **Owner**: The person who checked out the book
- **Move**: Lending the book to a friend (you can't use it)
- **Clone**: Photocopying the book (both have a copy)
- **Copy**: A business card (trivially duplicatable)
- **Drop**: Returning the book to the library

## Common Pitfalls

- ❌ Using a variable after it's been moved
- ❌ Expecting heap types to be Copy
- ❌ Using `.clone()` too eagerly (it's expensive)
- ❌ Forgetting that function calls transfer ownership
- ✅ Use references (`&T`) to avoid unnecessary moves
