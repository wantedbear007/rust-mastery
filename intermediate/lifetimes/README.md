# Rust Lifetimes

**File:** `src/main.rs`

## What Are Lifetimes?

Lifetimes are Rust's mechanism for ensuring that **references are always valid**. They are a **type-level contract** that the compiler uses to prevent dangling references, use-after-free, and iterator invalidation — all at compile time, with zero runtime cost.

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

The `'a` annotation says: "the returned reference lives as long as the **shorter** of `x` and `y`."

---

## Lifetime Annotations as Type-Level Contracts

Think of lifetimes as a **kind of generic parameter** — instead of abstracting over types, they abstract over **borrow durations**:

```rust
// Generic over type T and lifetime 'a
fn borrow<'a, T>(x: &'a T) -> &'a T { x }
```

The compiler uses lifetimes to verify three rules:

1. **Every reference has a lifetime** — inferred or explicit.
2. **References cannot outlive their data** — the data must stay alive at least as long as the reference.
3. **Mutable references are exclusive** — only one `&mut T` at a time.

---

## Lifetime Elision Rules

You don't always need to write explicit lifetimes. Rust elides (infers) them using these rules:

| Rule | Description |
|---|---|
| 1 | Each **input** reference gets its own lifetime parameter |
| 2 | If there is **exactly one** input lifetime, it is assigned to all **output** references |
| 3 | If there are multiple input lifetimes but one is `&self` or `&mut self`, the output references get `self`'s lifetime |

### Before and After Elision

```rust
// What you write:
fn first_word(s: &str) -> &str { ... }

// What the compiler infers:
fn first_word<'a>(s: &'a str) -> &'a str { ... }
```

```rust
// What you write:
fn get(&self, index: usize) -> &T { ... }

// What the compiler infers:
fn get<'a>(&'a self, index: usize) -> &'a T { ... }
```

```rust
// What you write:
fn announce_and_longest<'a>(x: &'a str, y: &'a str, announcement: &str) -> &'a str

// Rule 2 does NOT apply (multiple input lifetimes)
// Rule 3 does NOT apply (no &self)
// You must annotate the return lifetime explicitly
```

---

## Struct Lifetime Parameters

Structs that hold references **must** include lifetime annotations:

```rust
struct Excerpt<'a> {
    part: &'a str,
    metadata: &'a str,
}

fn main() {
    let novel = String::from("Call me Ishmael...");
    let first_sentence = novel.split('.').next().expect("no sentence");
    let excerpt = Excerpt {
        part: first_sentence,
        metadata: &novel,
    };
    // excerpt cannot outlive novel
}
```

### Lifetime Constraints

```rust
impl<'a> Excerpt<'a> {
    fn level(&self) -> i32 {
        3 // no reference return — no lifetime needed
    }

    fn part(&self) -> &str {
        self.part // elided to &'a str — same as struct's lifetime
    }
}
```

---

## The `'static` Lifetime

`'static` means the reference is **valid for the entire program duration**. It does **not** mean "lives forever" — it means the data behind the reference is never deallocated.

### True `'static` — String Literals

```rust
let s: &'static str = "hello world"; // stored in the binary's data segment
```

### False `'static` — Common Misconception

```rust
fn returns_static() -> &'static str {
    let s = String::from("hello");
    &s // ERROR: s does not live long enough
}
```

However, **leaked memory** has static lifetime:

```rust
fn leaked() -> &'static str {
    Box::leak("hello".to_string().into_boxed_str())
}
```

### `'static` as a Bound

`T: 'static` means **T does not contain any non-static references**. It is commonly seen in thread spawning:

```rust
fn spawn<F>(f: F) where F: FnOnce() + Send + 'static { ... }
```

This ensures the closure cannot reference data that might be dropped before the thread finishes.

---

## Subtyping and Variance

Lifetimes form a **partial order**: `'a: 'b` means `'a` outlives `'b` (or `'a` is a subtype of `'b`). Variance describes how lifetimes interact with generic types:

| Type | Variance | What It Means |
|---|---|---|
| `&'a T` | **Covariant** in `'a` and `T` | Can shorten lifetime |
| `&'a mut T` | **Invariant** in `'a` and **Covariant** in `T` | Cannot shorten `'a` (safety!) |
| `Box<T>` | **Covariant** in `T` | Standard subtyping |
| `Cell<T>` | **Invariant** in `T` | Interior mutability forbids subtyping |
| `fn(T) -> U` | **Contravariant** in `T`, **Covariant** in `U` | Function arguments are contravariant |

```rust
fn shorten<'a, 'b>(x: &'a i32) -> &'b i32
where
    'a: 'b, // 'a outlives 'b
{
    x // Covariance allows shortening &'a i32 to &'b i32
}
```

---

## NLL (Non-Lexical Lifetimes)

Before NLL (stabilized in Rust 2018 edition), lifetimes followed **lexical scopes**:

```rust
// With NLL — compiles fine:
let mut x = 5;
let r = &x;
println!("{}", r);
x = 10; // No conflict — r is no longer used after println!

// Without NLL (old borrow checker):
// ERROR: cannot assign to x because it is borrowed
```

NLL allows the borrow checker to reason about **when** a reference is actually used, not just **where** it is in scope. This makes Rust more ergonomic without sacrificing safety.

---

## When and Why Lifetimes Are Needed

Lifetimes are needed when a function or type **returns a reference** or **stores a reference**:

| Scenario | Lifetimes Needed? |
|---|---|
| Function taking and returning owned values | No |
| Function taking a reference, returning owned | No |
| Function taking a reference, returning reference | Yes |
| Struct with owned fields only | No |
| Struct with reference fields | Yes |
| `impl` blocks for reference-having structs | Yes (on the struct and impl) |

### They Are Needed For

1. **Memory safety without GC** — the compiler proves references are valid at compile time.
2. **Fearless concurrency** — prevents data races via borrow checking.
3. **API documentation** — lifetimes express borrowing relationships in the type signature.

---

## Common Lifetime Errors

| Error | Cause | Fix |
|---|---|---|
| `borrowed value does not live long enough` | Reference outlives its data | Restructure lifetimes or clone |
| `cannot return value referencing local variable` | Returning reference to stack data | Return owned value or accept data by reference |
| `lifetime may not live long enough` | Wrong or missing lifetime annotation | Add correct bound like `'a: 'b` |
| `the parameter type `T` may not live long enough` | `T` might contain references | Add `T: 'a` bound |

---

## Running

```bash
cargo run -p intermediate-lifetimes
```
