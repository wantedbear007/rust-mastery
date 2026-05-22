# Enums

**File: `src/main.rs`** | Run: `cargo run -p beginner-enums`

## Learning Objectives

- Define enums with multiple variants
- Create data-carrying variants (named and unnamed fields)
- Use `Option<T>` and `Result<T, E>` with real-world examples
- Implement methods on enums
- Understand enum memory layout and niche optimization
- Use Option combinators: `map`, `and_then`, `unwrap_or`, `take`, `replace`
- Use Result combinators: `map`, `map_err`, `and_then`, `or_else`, `unwrap`, `expect`
- Decide when to use `Option` vs `Result`

## Enum Variant Types

```rust
// No data:
enum Message { Quit }

// Named fields (struct variant):
enum Message { Move { x: i32, y: i32 } }

// Tuple data (tuple variant):
enum Message { Write(String) }

// All together:
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColour(u8, u8, u8),
}
```

## Memory Layout

Enums store a **discriminant** (tag) + the largest variant (payload):

```
Option<i32> layout:
+------+--------+
| tag  | i32    |
+------+--------+
| 1 bit| 4 bytes|  (niche optimization can eliminate the tag)
```

### Niche Optimization

`Option<&T>` is the same size as `&T` because the compiler uses the null pointer value to represent `None`:

```
Size of &T:             8 bytes (64-bit pointer)
Size of Option<&T>:     8 bytes (null = None)
```

## Option vs Result

| Aspect        | `Option<T>`              | `Result<T, E>`            |
|---------------|--------------------------|---------------------------|
| Meaning       | Value may be absent      | Operation may fail        |
| Error info    | None (`None`)            | Yes (`Err(e)`)            |
| When to use   | Lookups, optional fields | I/O, parsing, validation  |
| Examples      | `.get()`, `.first()`     | File open, parse, network |

## Common Pitfalls

- ❌ Forgetting that `unwrap()` panics on `None`/`Err`
- ❌ Using nested `match` instead of combinators (`map`, `and_then`)
- ❌ Confusing `Option` and `Result` semantics
- ❌ Using `unwrap` instead of `expect` (expect gives context)
- ✅ Prefer `expect("message")` over `unwrap()` in production code
- ✅ Use combinators like `.map()`, `.and_then()` for clean chains
