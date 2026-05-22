# Async Rust with Tokio

## Module Overview

This module explores Rust's async/await system powered by the Tokio runtime. Async programming enables handling thousands of concurrent I/O-bound operations without the overhead of OS threads. Tokio is the de facto standard async runtime in Rust, providing an event-driven, non-blocking I/O platform with work-stealing task scheduling.

## Theory

### The Async Runtime Model

Async runtimes are built on two key components:

1. **Executor (Scheduler)** — Manages tasks and decides which task runs next. Tokio uses a multi-threaded, work-stealing executor.
2. **Reactor (I/O Driver)** — Monitors I/O sources (sockets, timers, pipes) using OS mechanisms like `epoll` (Linux), `kqueue` (macOS), or `IOCP` (Windows). When I/O is ready, the reactor wakes the waiting task.

```
┌──────────────────────────────────────────────┐
│              Tokio Runtime                    │
│                                                │
│  ┌──────────────────┐ ┌──────────────────┐    │
│  │   Worker Thread  │ │   Worker Thread  │    │
│  │                  │ │                  │    │
│  │  ┌──┐ ┌──┐ ┌──┐ │ │  ┌──┐ ┌──┐ ┌──┐ │    │
│  │  │T1│ │T2│ │T3│ │ │  │T4│ │T5│ │T6│ │    │
│  │  └──┘ └──┘ └──┘ │ │  └──┘ └──┘ └──┘ │    │
│  └──────────────────┘ └──────────────────┘    │
│           │                        │          │
│           └──────────┬─────────────┘          │
│                      │                        │
│              ┌───────▼───────┐                │
│              │  I/O Reactor  │                │
│              │ (epoll/kqueue)│                │
│              └───────────────┘                │
└──────────────────────────────────────────────┘
```

### Cooperative Scheduling

Unlike OS threads (preemptively scheduled), async tasks are **cooperatively** scheduled — a task runs until it voluntarily yields at a `.await` point. This is why calling `std::thread::sleep` in an async task blocks the entire worker thread.

### What Happens at .await

When you write `future.await`:
1. The function returns a `Future` (state machine)
2. The state machine advances to check if the inner future is `Ready`
3. If `Pending`, control returns to the runtime
4. The runtime parks the task and picks another
5. When I/O completes, the reactor wakes the task
6. The task is placed back on the run queue

## Key Concepts

### async fn and .await

```rust
async fn fetch_data(url: &str) -> Result<String, reqwest::Error> {
    let response = reqwest::get(url).await?;
    let body = response.text().await?;
    Ok(body)
}
```

The `async fn` keyword transforms the function into one that returns a `Future`. The future does nothing until it is awaited.

### tokio::spawn for Concurrent Tasks

```rust
let handle = tokio::spawn(async {
    do_some_work().await;
    "done"
});
let result = handle.await.unwrap();
```

Spawned tasks run concurrently on the runtime's thread pool. Each task is lightweight (~few KB of memory).

### join! — Wait for All

```rust
let (a, b, c) = tokio::join!(task_a(), task_b(), task_c());
// All three run concurrently. Total time = max, not sum.
```

`join!` runs multiple futures concurrently and waits for ALL to complete. Like `Promise.all` in JavaScript.

### select! — Race Futures

```rust
tokio::select! {
    result = op1() => println!("op1 won: {result}"),
    result = op2() => println!("op2 won: {result}"),
}
```

`select!` returns when the FIRST future completes. The losing futures are dropped (cancelled).

### Timeouts

```rust
match timeout(Duration::from_secs(5), slow_operation()).await {
    Ok(result) => println!("Completed: {result}"),
    Err(_) => println!("Timed out!"),
}
```

### Channels: oneshot and mpsc

```rust
// oneshot — send exactly one value
let (tx, rx) = tokio::sync::oneshot::channel::<String>();
tokio::spawn(async move { tx.send("hello".into()).unwrap(); });
let msg = rx.await.unwrap();

// mpsc — many producers, one consumer
let (tx, mut rx) = tokio::sync::mpsc::channel::<u32>(32);
let tx2 = tx.clone();
tokio::spawn(async move { tx.send(1).await.unwrap(); });
tokio::spawn(async move { tx2.send(2).await.unwrap(); });
drop(tx); // close sender side
while let Some(v) = rx.recv().await { println!("got {v}"); }
```

### Runtime Configuration

```rust
#[tokio::main(flavor = "current_thread")] // single worker thread
async fn main() {}

#[tokio::main] // multi-threaded (default, one thread per CPU)
async fn main() {}
```

## Common Mistakes

1. **Blocking in async tasks** — Never call `std::thread::sleep` or perform CPU-heavy work inside async tasks. Use `tokio::task::spawn_blocking` instead.
2. **Holding locks across .await** — This can cause deadlocks. Scoped locks should be dropped before `.await`.
3. **No backpressure** — Bounded channels with backpressure prevent unbounded memory growth.
4. **Over-spawning** — If tasks are very short-lived, the overhead of spawning may outweigh the benefit.

## When to Use Async

**Good fit**: I/O-bound workloads, web servers, database clients, proxies, chat servers, any system handling many concurrent connections.

**Bad fit**: CPU-bound computations, simple scripts, when you need true parallelism (use `std::thread` or `rayon`).

## Related Modules

- **async_traits** — Async functions in trait definitions and dynamic dispatch
- **pinning** — The `Pin` type required for self-referential async state machines
- **threading** — OS threads for CPU-bound parallel work
- **channels** — Message passing in async and sync contexts
- **networking** — TCP/UDP built on top of async I/O

## Learning Outcomes

- Write async functions and understand how the state machine compiles
- Spawn concurrent tasks with `tokio::spawn`
- Use `join!`, `select!`, and `timeout` for concurrency patterns
- Communicate between tasks using channels
- Configure the Tokio runtime for different workloads
- Avoid common pitfalls like blocking and lock-held-across-await

## Interview Questions

1. How does Rust's async/await differ from OS threads?
2. What is cooperative scheduling and why does it matter?
3. Explain work-stealing in Tokio's scheduler.
4. What happens when you call `std::thread::sleep` in an async task?
5. How does `select!` handle losing futures?
6. What is the difference between `join!` and `select!`?
7. When would you use `spawn_blocking` instead of `spawn`?
8. How does Tokio's reactor detect I/O readiness?

## Keywords

`async`, `await`, `Future`, `Tokio`, `tokio::spawn`, `tokio::join!`, `tokio::select!`, `tokio::sync::mpsc`, `tokio::sync::oneshot`, `work-stealing`, `cooperative scheduling`, `non-blocking I/O`, `epoll`, `kqueue`, `spawn_blocking`, `runtime`, `reactor`, `executor`, `task`, `JoinHandle`
