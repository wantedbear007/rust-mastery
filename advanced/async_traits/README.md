# Async Traits

## Module Overview

This module covers the challenge of using async functions in Rust's trait system. Before Rust 1.75, you could not write `async fn` directly in a trait definition — you had to return `Pin<Box<dyn Future>>` or use crates like `async-trait`. With the stabilized `impl Trait` in trait return position, you can now write `async fn` in traits, but there are still important nuances around lifetime capture, dynamic dispatch, and Send bounds.

## Theory

### The Problem: async fn in Traits

An `async fn` desugars to a function returning `impl Future<Output = T>`. Traits historically did not support `impl Trait` in return position, so you could not write:

```rust
// This did not compile before Rust 1.75
trait Fetcher {
    async fn fetch(&self) -> Result<String, Error>;
}
```

The compiler would say: "`impl Trait` is not allowed in paths of trait declarations."

### The Solution: Desugaring to Pin<Box<dyn Future>>

Before the language feature stabilized, you had to manually desugar:

```rust
use std::future::Future;
use std::pin::Pin;

trait Fetcher {
    fn fetch(&self) -> Pin<Box<dyn Future<Output = Result<String, Error>> + Send>>;
}
```

This works but requires heap allocation (`Box`), has dynamic dispatch overhead, and is verbose.

### The async-trait Crate

The popular `async-trait` crate automates this desugaring using a procedural macro:

```rust
use async_trait::async_trait;

#[async_trait]
trait Fetcher {
    async fn fetch(&self) -> Result<String, Error>;
}
```

The `#[async_trait]` macro transforms each `async fn` into a method returning `Pin<Box<dyn Future + Send>>`. This adds overhead from the heap allocation and vtable dispatch.

### Stabilized async fn in Traits (Rust 1.75+)

Modern Rust allows `async fn` in traits directly, with some caveats around lifetime capture:

```rust
trait Fetcher {
    async fn fetch(&self) -> Result<String, Error>;
}
```

This desugars to `impl Future<Output = Result<String, Error>>` with the lifetime of `&self` automatically captured.

## Key Patterns

### Static Dispatch (impl Trait)

```rust
trait Processor {
    async fn process(&self, input: &str) -> String;
}

async fn run<P: Processor>(processor: &P) {
    let result = processor.process("hello").await;
    println!("{result}");
}
```

This monomorphizes at compile time — no allocation or vtable overhead.

### Dynamic Dispatch with Send Bound

```rust
trait Processor {
    async fn process(&self, input: &str) -> String;
}

async fn run(processor: &dyn Processor) {
    let result = processor.process("hello").await;
    println!("{result}");
}
```

When using `dyn Processor`, the compiler needs to know if the returned future is `Send`. In some cases you may need to explicitly add `+ Send`:

```rust
trait Processor: Send {
    async fn process(&self, input: &str) -> String;
}
```

### Async Trait Objects

For dynamic dispatch with async methods, the trait object must be `Send` if the future will be spawned on a multi-threaded runtime:

```rust
#[async_trait]
trait Handler: Send {
    async fn handle(&self, request: Request) -> Response;
}

// Now we can use Box<dyn Handler> across threads
```

### Lifetime Challenges

Async trait methods can capture lifetimes, which affects the returned future:

```rust
trait Parser {
    async fn parse<'a>(&self, input: &'a str) -> &'a str; // lifetime captured
}

// The returned future borrows from both &self and input
```

## Common Mistakes

1. **Missing Send bound** — Tokio's multi-thread runtime requires spawned futures to be `Send`. If your async trait method returns a non-Send future, use `#[async_trait(?Send)]`.
2. **Accidentally boxed overhead** — Using `#[async_trait]` or `dyn` always involves heap allocation and dynamic dispatch. For hot paths, prefer static dispatch.
3. **Lifetime elision confusion** — In async trait methods, elided lifetimes in `&self` are captured in the returned future. This can cause borrow-checker issues.
4. **Async in trait mismatch** — When using dynamic dispatch, ensure the trait is object-safe. Methods returning `impl Future` are object-safe.

## Related Modules

- **async_tokio** — Async runtime fundamentals
- **pinning** — Pin needed for self-referential async state machines
- **proc_macros** — How `#[async_trait]` works under the hood

## Learning Outcomes

- Write async fn in trait definitions (Rust 1.75+)
- Understand the desugaring from async fn to Future-returning methods
- Use `#[async_trait]` for older Rust editions or Send-bound needs
- Choose between static and dynamic dispatch for async traits
- Handle lifetime capture in async trait methods

## Interview Questions

1. Why couldn't Rust support `async fn` in traits initially?
2. How does the `async-trait` crate work under the hood?
3. What is the overhead of `#[async_trait]` compared to native `async fn in traits`?
4. How do you make an async trait method compatible with Tokio's multi-thread runtime?
5. What is the return type of an `async fn` in a trait?

## Keywords

`async trait`, `#[async_trait]`, `impl Future`, `Pin<Box<dyn Future>>`, `Send bound`, `trait object`, `dynamic dispatch`, `static dispatch`, `async fn in trait`, `object safety`, `lifetime capture`, `desugaring`
