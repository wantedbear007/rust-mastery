# Rust Generics

**File:** `src/main.rs`

## What Are Generics?

Generics enable writing code that works with **multiple types** while maintaining
**compile-time type safety**. Instead of writing separate functions for `i32`,
`f64`, `String`, etc., you write one generic version.

```rust
fn identity<T>(x: T) -> T { x }
```

---

## Concepts Demonstrated

| Concept | Description |
|---|---|
| **Generic Functions** | `fn foo<T>(x: T) -> T` |
| **Generic Structs** | `struct Point<T> { x: T, y: T }` |
| **Generic Enums** | `enum Option<T> { Some(T), None }` |
| **Generic Methods** | `impl<T> Point<T> { fn x(&self) -> &T }` |
| **Const Generics** | `fn foo<const N: usize>()` — parameterize by value |
| **Generic Defaults** | `struct HashMap<K, V, S = RandomState>` |
| **Turbofish** | `::<Type>` syntax for explicit type annotation |
| **Multiple Params** | `struct Pair<A, B>` |

---

## Monomorphization

```
Generic code         Compiler sees concrete instantiations
    │                              │
    │ fn identity<T>               │ identity::<i32>(42)
    │   (x: T) -> T                │ identity::<&str>("hi")
    │                              │ identity::<f64>(3.14)
    ▼                              ▼
                         ┌──────────────────┐
                         │  identity_i32    │
                         │  identity_str    │
                         │  identity_f64    │
                         └──────────────────┘
                        Each is independently optimized
```

**Tradeoffs:**

| Pros | Cons |
|---|---|
| Zero runtime overhead | Larger binary (code bloat) |
| Full inlining possible | Longer compile times |
| Static dispatch (fast) | More generated code |

---

## Const Generics

Stabilized in Rust 1.51, const generics allow types to depend on **values**:

```rust
struct FixedArray<T, const N: usize> {
    items: [T; N];
}
```

This enables types like `[u8; 3]` and `[u8; 5]` to be different types, while
still writing generic code over `N`.

---

## Turbofish

When Rust can't infer generic types, use turbofish `::<>`:

```rust
let n = "42".parse::<u64>().unwrap();
let v: Vec<i32> = (0..5).collect::<Vec<i32>>();
```

---

## Performance

Generics are a **zero-cost abstraction** — they incur no runtime overhead
compared to handwritten code. The compiler monomorphizes each generic
instantiation and optimizes each independently.

---

## Running

```bash
cargo run -p intermediate-generics
```
