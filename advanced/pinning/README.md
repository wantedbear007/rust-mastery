# Pinning in Rust

## Module Overview

This module covers `Pin<P>`, one of Rust's more advanced and misunderstood concepts. `Pin` ensures that a value is never moved after it has been pinned. This is critical for self-referential structs, which hold pointers to their own fields — if the struct moved, those pointers would dangle. Pinning is the foundation that makes async/await possible in Rust.

## Theory

### Why Do We Need Pin?

Consider this self-referential struct:

```rust
struct SelfReferential {
    data: String,
    ptr: *const String, // points to self.data
}

fn main() {
    let mut sr = SelfReferential {
        data: String::from("hello"),
        ptr: std::ptr::null(),
    };
    sr.ptr = &sr.data as *const String;

    // Now move sr!
    let moved = sr; // sr.ptr still points to the old location → DANGLING POINTER!
    println!("{:?}", unsafe { &*moved.ptr }); // UNDEFINED BEHAVIOR
}
```

`Pin` prevents this by ensuring that once you have a `Pin<&mut T>` or `Pin<&T>`, the value behind the reference can never be moved.

### The Pin Type

```rust
use std::pin::Pin;

let data = String::from("hello");

// Pin a Box containing the data
let pinned: Pin<Box<String>> = Box::pin(data);

// We can still access the data safely
println!("{}", pinned.as_ref().len());

// But we CANNOT get a &mut String that would allow moving the value
// let mut_ref: &mut String = ??? // Not possible through Pin
```

### Pin and the Async State Machine

Every `async fn` compiles to a state machine (a struct implementing `Future`). This state machine may hold references to its own fields (e.g., a reference to a local variable across a `.await` point). Therefore, the `Future` must be pinned before it can be polled:

```rust
// This is what Poll<()> looks like conceptually:
trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

The `self: Pin<&mut Self>` parameter ensures the future is pinned before polling, which is safe only if the future is self-referential.

### Creating Pinned Values

There are two main ways to pin a value:

```rust
use std::pin::Pin;

// 1. Pin<Box<T>> — heap-allocated
let pinned: Pin<Box<String>> = Box::pin("hello".to_string());

// 2. Pin<&mut T> — stack-pinned (requires unsafe)
let mut data = "hello".to_string();
let pinned: Pin<&mut String> = unsafe { Pin::new_unchecked(&mut data) };
```

For stack pinning, use the `pin!` macro:

```rust
use std::pin::pin;

let mut data = "hello".to_string();
let pinned = pin!(&mut data); // safe, no unsafe needed
```

Or use the `pin-project` crate for structs with pinned fields:

```rust
use pin_project::pin_project;

#[pin_project]
struct MyStruct {
    #[pin]
    pinned_field: String,
    unpinned_field: u32,
}

let mut s = MyStruct {
    pinned_field: "hello".into(),
    unpinned_field: 42,
};

let pinned = Pin::new(&mut s);
// Access pinned field safely:
let p: Pin<&mut String> = pinned.as_mut().project().pinned_field;
// Access unpinned field:
let u: &mut u32 = pinned.as_mut().project().unpinned_field;
```

### Pin Projection

"Projection" means accessing a field of a pinned struct while maintaining the pinning guarantee. Safe projection requires careful design — the `pin-project` crate automates this:

```rust
use pin_project::pin_project;

#[pin_project]
struct Wrapper<T> {
    #[pin]
    inner: T,
    extra: u32,
}

fn process<T>(wrapper: Pin<&mut Wrapper<T>>) {
    let project = wrapper.project();
    // project.inner: Pin<&mut T>
    // project.extra: &mut u32

    // We can mutate extra freely
    *project.extra += 1;

    // We can call poll on inner since it's pinned
    // inner.poll(cx)?;
}
```

### Pin and Drop

When a pinned value is dropped, the drop implementation must ensure that `Drop::drop` is called while the value is still pinned. This is guaranteed by the type system — `Pin::drop` is not implemented specially; the normal drop order applies.

### Stack Pinning vs Heap Pinning

| Aspect | Box::pin | stack pinning |
|--------|----------|---------------|
| Allocation | Heap-allocated | Stack-allocated |
| Cost | One allocation | Free |
| Safe construction | Yes (safe) | Needs `pin!` macro |
| Move after pin | Impossible | Impossible (borrow) |
| Lifetime | Owned, arbitrary | Tied to scope |

```rust
// Prefer Box::pin for owned, long-lived pinned values
// Prefer pin! for temporary, scoped pinned values
```

## Common Mistakes

1. **Moving a pinned value** — Once pinned, a value must never move. `Pin` prevents this at the type level, but unsafe code can violate this guarantee.
2. **Forgetting Pin projection rules** — Writing custom `Pin` projections without `pin-project` is error-prone. The pinned field must not implement `Drop` or be `Unpin`.
3. **Unpin confusion** — Most types (all primitives, `Vec`, `String`, `Box`) implement `Unpin`, meaning they are safe to move even after pinning. Only self-referential types actually need `Pin`.
4. **Unsafe Pin::new_unchecked** — You must guarantee the value won't move for the lifetime of the `Pin`. Violating this is UB.

## The Unpin Trait

`Unpin` is an auto trait. Most types implement it. If a type implements `Unpin`, `Pin<&mut T>` and `&mut T` are interchangeable — pinning is a no-op. Only types with self-referential semantics (like async state machines) are `!Unpin`.

```rust
use std::marker::Unpin;

fn is_unpin<T: Unpin>() {}
fn is_not_unpin<T: ?Sized + !Unpin>() {}

is_unpin::<String>();  // ✅ Almost everything is Unpin
is_unpin::<Vec<u8>>(); // ✅

// The future created by async fn is often !Unpin
// is_unpin::<impl Future<Output = ()>>(); // ❌ When self-referential
```

## Related Modules

- **async_tokio** — Futures produced by async functions need pinning
- **async_traits** — Async trait methods return futures that may need pinning
- **memory_management** — The relationship between pinning and memory layout

## Learning Outcomes

- Understand why `Pin` exists (self-referential struct safety)
- Create pinned values with `Box::pin`, `pin!`, and `Pin::new`
- Use `pin-project` for safe pin projection
- Understand async state machines and why they require `Pin`
- Know the difference between `Pin` and `Unpin`

## Interview Questions

1. Why does Rust need `Pin`?
2. How does `Pin` relate to async/await and futures?
3. What is pin projection and why is it tricky?
4. What is the `Unpin` trait? How is it different from `Pin`?
5. What is the difference between `Box::pin` and the `pin!` macro?
6. Can you safely move a value out of a `Pin`?
7. How does `pin-project` prevent unsound pin projections?

## Keywords

`Pin`, `Pinned`, `Unpin`, `!Unpin`, `Pin<Box<T>>`, `Pin<&mut T>`, `box::pin`, `pin!`, `pin-project`, `pin projection`, `self-referential struct`, `async state machine`, `Future::poll`, `Pin::new_unchecked`, `Pin::as_ref`, `Pin::as_mut`, `project`, `pin! macro`
