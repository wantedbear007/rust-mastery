# Rust Closures

**File:** `src/main.rs`

## What Are Closures?

Closures are **anonymous functions** that can **capture variables** from their surrounding scope. Unlike function pointers (`fn(T) -> U`), closures can access the environment where they are defined.

```rust
let x = 10;
let add_to_x = |y| x + y;
assert_eq!(add_to_x(5), 15);
```

---

## The Three Closure Traits

Every closure automatically implements one or more of the `Fn`, `FnMut`, and `FnOnce` traits. The compiler chooses the most permissive trait the closure qualifies for.

| Trait | Signature | Capture Mode | Can Call Multiple Times |
|---|---|---|---|
| `FnOnce` | `FnOnce() -> T` | By move | Once (consumes self) |
| `FnMut` | `FnMut() -> T` | By mutable reference | Multiple times |
| `Fn` | `Fn() -> T` | By immutable reference | Multiple times |

### `FnOnce` — Callable Once

`FnOnce` closures can be called **at most once** because they consume captured values:

```rust
let s = String::from("hello");
let consume = || drop(s);
consume();
// consume(); // ERROR: s already dropped
```

### `FnMut` — Callable Multiple Times, Can Mutate

`FnMut` closures can mutate their captured environment:

```rust
let mut count = 0;
let mut increment = || count += 1;
increment();
increment();
assert_eq!(count, 2);
```

### `Fn` — Callable Multiple Times, Read-Only

`Fn` closures only read captured values and can be called any number of times:

```rust
let msg = "hi";
let greet = || println!("{}", msg);
greet();
greet(); // fine — msg is immutably borrowed
```

---

## Capture Modes

Closures capture variables in three ways, chosen automatically by the compiler:

| Capture Mode | How | Effect on Outer Variable |
|---|---|---|
| **By immutable reference** | `&T` | Outer variable still usable |
| **By mutable reference** | `&mut T` | Outer variable borrowed mutably |
| **By value (move)** | `T` | Outer variable moved in, no longer usable |

Force move semantics with the `move` keyword:

```rust
let v = vec![1, 2, 3];
let closure = move || println!("{:?}", v);
// println!("{:?}", v); // ERROR: v was moved
```

Use `move` primarily when:
- The closure will outlive the current scope (e.g., spawned thread)
- You need owned data inside the closure

---

## Closures as Function Arguments

Closures are passed via generics bound by the appropriate trait:

```rust
fn call_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(x) + f(x)
}
```

For more complex bounds, use `where` clauses:

```rust
fn apply<F>(f: F, x: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    f(x)
}
```

### Taking `FnOnce`

Since `FnOnce` consumes self, you need to accept it by value (or use `Box<dyn FnOnce>`):

```rust
fn call_once<F: FnOnce()>(f: F) {
    f();
}
```

### Returning Closures

Returning closures requires `impl Trait` or `Box<dyn Trait>`:

```rust
fn make_adder(x: i32) -> impl Fn(i32) -> i32 {
    move |y| x + y
}
```

---

## Performance: Zero-Cost Abstraction

Closures are **zero-cost** — the compiler monomorphizes each closure into a unique anonymous struct that implements the appropriate trait. There is **no heap allocation** (unless boxed), and calls are **statically dispatched** (inlined) when the concrete type is known.

```rust
// This compiles down to the same machine code as writing x + y directly
let add = |x, y| x + y;
add(3, 4);
```

Only when you write `Box<dyn Fn(i32) -> i32>` do you pay for dynamic dispatch (vtable lookup).

---

## Closures vs Function Pointers

| Aspect | Closure | Function Pointer `fn(T) -> U` |
|---|---|---|
| Captures environment | Yes | No |
| Size | Size of captured data | One machine word |
| Heap allocation | No (unless boxed) | Never |
| Dispatch | Static (default) or dynamic | Always a pointer |
| Trait bound | `Fn` / `FnMut` / `FnOnce` | Converts to all three if no captures |

A non-capturing closure coerces to a function pointer:

```rust
let add = |x, y| x + y;
let fp: fn(i32, i32) -> i32 = add;
```

---

## Common Mistakes

### 1. `move` Without Need

Unnecessarily using `move` can prevent borrowing and force cloning:

```rust
let data = vec![1, 2, 3];
// BAD: moves data even though we only need &data
let bad: Box<dyn Fn() -> i32> = Box::new(move || data[0]);

// GOOD: borrow instead
let good: Box<dyn Fn() -> i32> = Box::new(|| data[0]);
println!("{:?}", data); // still usable
```

### 2. Unintended Captures

Closures capture the **entire variable**, even when you only use one field:

```rust
struct Large { a: String, b: [u8; 1024] }
let large = Large { a: "hi".into(), b: [0; 1024] };
let closure = || println!("{}", large.a);
// large.b is now also borrowed — entire `large` is captured
```

Workaround: extract the field before capturing, or use a separate reference.

### 3. Calling `FnOnce` Twice

```rust
fn consume<F: FnOnce()>(f: F) {
    f();
    // f(); // ERROR: f was consumed
}
```

### 4. Closure Mutability Confusion

Closures that mutate captures must be bound as `let mut`:

```rust
let mut x = 0;
let mut inc = || x += 1; // must be let mut
inc();
```

---

## Related Topics

- **Iterators** — iterator adapters (`map`, `filter`, `for_each`) take closures
- **Function pointers** — `fn(T) -> U`, cannot capture
- **Thread spawning** — `thread::spawn` requires `move` closures with `Send`
- **`Box<dyn Fn>`** — trait objects for heterogeneous closure storage

---

## Running

```bash
cargo run -p intermediate-closures
```
