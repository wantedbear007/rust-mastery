# Channels and Message Passing

## Module Overview

This module covers message passing between threads and tasks using channels. Rust's channel implementations follow the CSP (Communicating Sequential Processes) model, popularized by Go. The core idea: **do not communicate by sharing memory; instead, share memory by communicating.** Channels provide a safe, deadlock-free alternative to shared-state concurrency when used correctly.

## Theory

### The Channel Model

A channel has two endpoints: a **sender** (transmitter) and a **receiver**. The sender pushes values into the channel; the receiver pulls values out. In Rust, the type system ensures that values sent through a channel are moved (not copied), which eliminates data races at compile time.

```
┌──────────┐    ┌────────────────────┐    ┌──────────┐
│ Sender 1 │───▶│                    │◀───│ Receiver │
├──────────┤    │      Channel       │    └──────────┘
│ Sender 2 │───▶│   (bounded queue)  │
├──────────┤    └────────────────────┘
│ Sender 3 │───▶
└──────────┘
```

### Bounded vs Unbounded

- **Bounded channels** — Fixed capacity. Senders block (or return error) when the channel is full. Provides backpressure.
- **Unbounded channels** — Unlimited capacity. Senders never block, but memory can grow unboundedly if the receiver is slow.

### Rust's Channel Implementations

Rust provides three main channel families:

#### std::sync::mpsc

The standard library's multi-producer, single-consumer channel. Sender is `Send + Clone`; Receiver is `Send` but not cloneable.

```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel(); // unbounded
let tx2 = tx.clone();

thread::spawn(move || { tx.send("hello").unwrap(); });
thread::spawn(move || { tx2.send("world").unwrap(); });

for received in rx {
    println!("Got: {received}");
}
// Prints "hello" and "world" (order depends on scheduling)
```

The `rx` iterator blocks on `recv()` and stops when all senders are dropped.

#### crossbeam::channel

The `crossbeam` crate provides a superior channel implementation with both bounded and unbounded variants, select macros, and better performance.

```rust
use crossbeam::channel;
use std::thread;

let (tx, rx) = channel::bounded(4);

for i in 0..5 {
    let tx = tx.clone();
    thread::spawn(move || {
        tx.send(i).unwrap();
    });
}
drop(tx); // close sender side

// Receive until all senders are gone
while let Ok(msg) = rx.recv() {
    println!("Received: {msg}");
}
```

Crossbeam also supports `select!`:

```rust
use crossbeam::channel::{bounded, select};

let (tx1, rx1) = bounded(1);
let (tx2, rx2) = bounded(1);

tx1.send("first").unwrap();
tx2.send("second").unwrap();

select! {
    recv(rx1) -> msg => println!("rx1: {msg}"),
    recv(rx2) -> msg => println!("rx2: {msg}"),
}
```

#### tokio::sync::mpsc and oneshot

Tokio's async channels integrate with its runtime. See the async_tokio module for details, but here are the key differences:

- `tokio::sync::mpsc` — `.send()` is async (awaits if channel is full). Provides backpressure.
- `tokio::sync::oneshot` — Exactly one value. Used for request-response patterns.
- `tokio::sync::broadcast` — Multiple consumers, each receives every message.

### Patterns

#### Fan-Out (Worker Pool)

```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel::<Job>();
let rx = std::sync::Arc::new(std::sync::Mutex::new(rx));

for _ in 0..4 {
    let rx = rx.clone();
    thread::spawn(move || loop {
        let job = rx.lock().unwrap().recv().unwrap();
        process(job);
    });
}
```

#### Pipeline

Connect multiple channels in sequence, where each stage transforms data:

```
Input → [Stage 1] → chan1 → [Stage 2] → chan2 → [Stage 3] → Output
```

#### Request-Response (oneshot)

```rust
let (resp_tx, resp_rx) = oneshot::channel::<Response>();
tx.send(Request { data, respond_to: resp_tx }).await;
let response = resp_rx.await.unwrap();
```

## Common Mistakes

1. **Forgetting to drop the sender** — The receiver won't know the channel is closed until all senders are dropped. Always `drop(tx)` explicitly or use scoping.
2. **Deadlock with unbounded channels** — If the producer is faster than the consumer, unbounded channels grow memory without bound.
3. **Mutex-ing the receiver** — If you wrap the receiver in `Arc<Mutex<T>>`, be careful not to hold the lock for too long.
4. **Using mpsc for broadcast** — `std::sync::mpsc` can only have one consumer. Use `tokio::sync::broadcast` or `bus` crate for publish-subscribe.

## Related Modules

- **threading** — OS threads to pair with channels for parallelism
- **async_tokio** — Async channels with backpressure
- **arc_mutex** — Shared-state alternative to channels

## Learning Outcomes

- Use `std::sync::mpsc` for basic thread communication
- Use `crossbeam::channel` for performant bounded/unbounded channels
- Implement worker pools and pipelines with channels
- Understand backpressure and bounded vs unbounded trade-offs
- Choose between channels and shared state for different scenarios

## Interview Questions

1. What is the difference between a bounded and unbounded channel?
2. Why does `std::sync::mpsc` not support multiple consumers?
3. How does channel closure work — how does the receiver know senders are done?
4. What is backpressure and how do channels provide it?
5. Compare channels vs `Arc<Mutex<T>>` — when would you use each?
6. How does `crossbeam::channel::select!` compare to `tokio::select!`?

## Keywords

`channel`, `mpsc`, `crossbeam`, `tokio::sync::mpsc`, `oneshot`, `broadcast`, `sender`, `receiver`, `backpressure`, `bounded`, `unbounded`, `message passing`, `CSP`, `worker pool`, `fan-out`, `pipeline`, `select!`, `recv`, `send`, `try_recv`
