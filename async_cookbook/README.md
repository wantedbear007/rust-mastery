# Async Rust Cookbook

> *"Async Rust gives you the throughput of threads with the efficiency of callbacks — and the complexity of both."*

A comprehensive guide to writing correct, performant async Rust code. Covers the Tokio runtime, task lifecycle, common patterns, and pitfalls.

---

## Table of Contents

- [Async/Await Primer](#asyncawait-primer)
- [Tokio Runtime](#tokio-runtime)
- [Task Lifecycle](#task-lifecycle)
- [Spawning Tasks](#spawning-tasks)
- [Channels: Select! and Join!](#channels-select-and-join)
- [Backpressure](#backpressure)
- [Cancellation](#cancellation)
- [Graceful Shutdown](#graceful-shutdown)
- [Common Async Mistakes](#common-async-mistakes)

---

## Async/Await Primer

### The Future Trait

At its core, async Rust is about the `Future` trait:

```rust
use std::pin::Pin;
use std::task::{Context, Poll};

trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}
```

A `Future` represents a value that may not be ready yet. The executor calls `poll()` to advance it. When it returns `Poll::Ready(val)`, the future is done. When it returns `Poll::Pending`, the future will notify the executor via the waker in the context when it's ready to be polled again.

### async/await Sugar

```rust
// This:
async fn fetch_data() -> Result<String, Error> {
    let response = http_get("https://example.com").await?;
    Ok(response)
}

// Desugars to approximately:
fn fetch_data() -> impl Future<Output = Result<String, Error>> {
    // Compiler generates a state machine implementing Future
    FetchDataFuture::new()
}
```

### What Happens at .await

```rust
async fn example() {
    // 1. Start execution (synchronous until first .await)
    let x = 5;

    // 2. Call poll() on the inner future
    //    If Ready: continue immediately
    //    If Pending: suspend and return Pending
    let result = some_operation().await;

    // 3. When poll() is called again (waker fires), resume here
    println!("{result}");
}
```

### The State Machine

The compiler transforms each `async fn` into an enum with a variant for each suspension point:

```rust
// Generated state machine (conceptual)
enum ExampleFuture {
    Start { x: i32 },
    AwaitingSomeOp { x: i32 },
    Done,
}
```

This is why async code is zero-cost — the state machine only stores the data needed at each suspension point.

---

## Tokio Runtime

### Multi-Threaded Runtime

```rust
#[tokio::main] // defaults to multi-thread
async fn main() {
    println!("Running on multi-threaded runtime");
}

// Equivalent to:
fn main() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        println!("Running on multi-threaded runtime");
    });
}
```

### Current-Thread Runtime

```rust
#[tokio::main(flavor = "current_thread")]
async fn main() {
    // Single-threaded: no Send requirement on spawned tasks
    // Good for: lightweight services, embedded, WASM
}

// Equivalent to:
fn main() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async { /* ... */ });
}
```

### Custom Runtime Configuration

```rust
use tokio::runtime::Builder;

fn main() {
    let rt = Builder::new_multi_thread()
        .worker_threads(4)         // Default: CPU cores
        .max_blocking_threads(512) // Default: 512
        .thread_name("my-worker")
        .thread_stack_size(2 * 1024 * 1024) // 2 MB stack
        .enable_io()               // Enable I/O driver
        .enable_time()             // Enable timer driver
        .build()
        .unwrap();

    rt.block_on(async {
        println!("Custom runtime running");
    });
}
```

### Runtime Internals

```
┌──────────────────────────────────────────┐
│              Tokio Runtime                │
├──────────────────────────────────────────┤
│  ┌──────────┐ ┌──────────┐ ┌──────────┐  │
│  │ Worker 1 │ │ Worker 2 │ │ Worker 3 │  │
│  │ (thread) │ │ (thread) │ │ (thread) │  │
│  └────┬─────┘ └────┬─────┘ └────┬─────┘  │
│       │            │            │         │
│  ┌────▼────────────▼────────────▼────┐    │
│  │       Global Run Queue            │    │
│  └───────────────────────────────────┘    │
│                                           │
│  ┌─────────────┐  ┌──────────────────┐    │
│  │  I/O Driver  │  │  Timer Wheel     │    │
│  │  (epoll/     │  │  (timers,        │    │
│  │   kqueue/    │  │   timeouts)      │    │
│  │   IOCP)      │  │                  │    │
│  └─────────────┘  └──────────────────┘    │
└──────────────────────────────────────────┘
```

---

## Task Lifecycle

### States

```rust
use tokio::task::JoinHandle;

async fn task_lifecycle() {
    // NEW: created with tokio::spawn
    let handle: JoinHandle<i32> = tokio::spawn(async {
        // RUNNING: actively being polled by a worker
        tokio::time::sleep(Duration::from_secs(1)).await;
        // SUSPENDED: waiting for timer
        // ... timer fires, returns to RUNNING ...
        42
    }); // COMPLETED or CANCELLED

    match handle.await {
        Ok(val) => println!("Task completed: {val}"),
        Err(e) => eprintln!("Task failed or cancelled: {e}"),
    }
}
```

### Task Size

```rust
// Each spawned task allocates at least:
// - One allocation for the task struct
// - The state machine (async fn size)
// - In multi-threaded runtime: Send requirements

// Minimize task size to reduce memory pressure:
// BAD: large task
tokio::spawn(async {
    let big_data = vec![0u8; 1024 * 1024];
    process(big_data).await;
});

// GOOD: move large data out
let big_data = vec![0u8; 1024 * 1024];
tokio::spawn(async move {
    process(big_data).await; // only moves the pointer
});
```

### Task Dumping

```rust
// With tokio-console:
// cargo install tokio-console
// Run your program with:
// TOKIO_CONSOLE_BIND=127.0.0.1:6669 cargo run
// Then in another terminal:
// tokio-console

// Or manually dump task state:
use std::backtrace::Backtrace;

tokio::spawn(async {
    let bt = Backtrace::capture();
    // Store bt somewhere for later inspection
});
```

---

## Spawning Tasks

### Basic Spawning

```rust
#[tokio::main]
async fn main() {
    // Spawn and forget (fire-and-forget)
    tokio::spawn(async {
        background_worker().await;
    });

    // Spawn and await
    let handle = tokio::spawn(async { 42 });
    let result = handle.await.unwrap();
}
```

### Scoped Tasks with JoinSet

```rust
use tokio::task::JoinSet;

#[tokio::main]
async fn main() {
    let mut set = JoinSet::new();

    for i in 0..10 {
        set.spawn(async move {
            process_item(i).await
        });
    }

    // Process results as they complete
    while let Some(result) = set.join_next().await {
        match result {
            Ok(val) => println!("Completed: {val:?}"),
            Err(e) => eprintln!("Failed: {e}"),
        }
    }
}
```

### Spawning Blocking Code

```rust
// BAD: blocking call in async context
async fn bad_handler() {
    let result = std::fs::read_to_string("config.toml")?;
    Ok(result)
}

// GOOD: spawn blocking on dedicated thread pool
async fn good_handler() -> Result<String, std::io::Error> {
    let result = tokio::task::spawn_blocking(|| {
        std::fs::read_to_string("config.toml")
    }).await.unwrap()?;
    Ok(result)
}
```

### Spawning with Limits

```rust
use tokio::sync::Semaphore;

#[tokio::main]
async fn main() {
    let semaphore = Semaphore::new(10); // max 10 concurrent tasks
    
    let mut handles = vec![];
    for item in 0..100 {
        let permit = semaphore.acquire().await.unwrap();
        handles.push(tokio::spawn(async move {
            let _permit = permit; // held for task duration
            process(item).await;
        }));
    }
    
    for h in handles {
        h.await.unwrap();
    }
}
```

---

## Channels: Select! and Join!

### Oneshot Channel

```rust
use tokio::sync::oneshot;

async fn oneshot_example() {
    let (tx, rx) = oneshot::channel();

    tokio::spawn(async move {
        // Send exactly one value
        tx.send(42).unwrap();
    });

    // Receive (returns Result<T, Error>)
    let value = rx.await.unwrap();
    println!("Received: {value}");
}
```

### MPSC (Multi-Producer, Single-Consumer)

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<i32>(32); // buffer: 32

    for i in 0..5 {
        let tx = tx.clone();
        tokio::spawn(async move {
            tx.send(i).await.unwrap();
        });
    }

    // Drop the sender to signal "no more messages"
    drop(tx);

    while let Some(msg) = rx.recv().await {
        println!("Got: {msg}");
    }
}
```

### Broadcast Channel

```rust
use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    let (tx, _) = broadcast::channel::<String>(16);

    // Subscriber 1
    let mut rx1 = tx.subscribe();
    tokio::spawn(async move {
        loop {
            match rx1.recv().await {
                Ok(msg) => println!("Subscriber 1: {msg}"),
                Err(_) => break,
            }
        }
    });

    // Subscriber 2 (lagsub = true: won't miss messages)
    let mut rx2 = tx.subscribe();
    tokio::spawn(async move {
        while let Ok(msg) = rx2.recv().await {
            println!("Subscriber 2: {msg}");
        }
    });

    tx.send("Hello everyone!".into()).unwrap();
}
```

### Watch Channel

```rust
use tokio::sync::watch;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = watch::channel("initial");

    tokio::spawn(async move {
        loop {
            rx.changed().await.unwrap();
            println!("Value changed to: {}", *rx.borrow());
        }
    });

    tx.send("update 1".into()).unwrap();
    tx.send("update 2".into()).unwrap();
    // Watcher sees the latest value
}
```

### Select! Macro

```rust
use tokio::select;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx1, mut rx1) = mpsc::channel(16);
    let (tx2, mut rx2) = mpsc::channel(16);

    loop {
        select! {
            Some(msg) = rx1.recv() => {
                println!("From channel 1: {msg}");
            }
            Some(msg) = rx2.recv() => {
                println!("From channel 2: {msg}");
            }
            else => break, // all channels closed
        }
    }
}
```

### Select with Cancellation

```rust
use tokio::select;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let mut should_exit = false;

    while !should_exit {
        select! {
            _ = sleep(Duration::from_secs(1)) => {
                println!("Tick");
            }
            _ = wait_for_shutdown_signal() => {
                println!("Shutting down...");
                should_exit = true;
            }
        }
    }
}

async fn wait_for_shutdown_signal() {
    // e.g., tokio::signal::ctrl_c().await.unwrap();
    tokio::signal::ctrl_c().await.unwrap();
}
```

### Join! Macro

```rust
use tokio::join;

#[tokio::main]
async fn main() {
    // Run multiple futures concurrently, wait for all
    let (result1, result2) = join!(
        async { fetch_data("url1").await },
        async { fetch_data("url2").await },
    );

    println!("Both completed: {result1:?}, {result2:?}");
}

// Equivalent with try_join! for Results:
async fn fetch_both() -> Result<(String, String), Error> {
    let results = tokio::try_join!(
        fetch_data("url1"),
        fetch_data("url2"),
    )?;
    Ok(results)
}
```

---

## Backpressure

### Why Backpressure Matters

Without backpressure, a fast producer can overwhelm a slow consumer, leading to unbounded memory growth and eventual OOM.

### Bounded Channels

```rust
use tokio::sync::mpsc;

// BAD: unbounded channel (can grow without limit)
let (tx, mut rx) = mpsc::unbounded_channel::<Message>();

// GOOD: bounded channel (producer blocks when full)
let (tx, mut rx) = mpsc::channel::<Message>(1024);
```

### Implementing Backpressure

```rust
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel::<i32>(100); // bounded buffer

    // Producer (respects backpressure)
    let producer = tokio::spawn(async move {
        for i in 0..1000 {
            // This will await if buffer is full
            // Natural backpressure!
            tx.send(i).await.unwrap();
        }
    });

    // Consumer (slow)
    let consumer = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            sleep(Duration::from_millis(10)).await; // slow processing
            println!("Processed: {msg}");
        }
    });

    producer.await.unwrap();
    consumer.await.unwrap();
}
```

### Rate Limiting

```rust
use tokio::time::{sleep, Duration, Instant};

struct RateLimiter {
    tokens: usize,
    max_tokens: usize,
    refill_rate: f64,
    last_refill: Instant,
}

impl RateLimiter {
    fn new(max_tokens: usize, refill_per_second: f64) -> Self {
        RateLimiter {
            tokens: max_tokens,
            max_tokens,
            refill_rate: refill_per_second,
            last_refill: Instant::now(),
        }
    }
    
    async fn acquire(&mut self) {
        loop {
            self.refill();
            if self.tokens > 0 {
                self.tokens -= 1;
                return;
            }
            sleep(Duration::from_millis(10)).await;
        }
    }
    
    fn refill(&mut self) {
        let now = Instant::now();
        let elapsed = now - self.last_refill;
        let new_tokens = (elapsed.as_secs_f64() * self.refill_rate) as usize;
        self.tokens = (self.tokens + new_tokens).min(self.max_tokens);
        self.last_refill = now;
    }
}
```

### Semaphore-Based Backpressure

```rust
use tokio::sync::Semaphore;

async fn process_with_backpressure(
    items: Vec<Item>,
    concurrency: usize,
) {
    let semaphore = Semaphore::new(concurrency);
    let mut handles = vec![];

    for item in items {
        let permit = semaphore.acquire().await.unwrap();
        handles.push(tokio::spawn(async move {
            let _permit = permit; // Released when task completes
            process_item(item).await;
        }));
    }

    for h in handles {
        h.await.unwrap();
    }
}
```

---

## Cancellation

### Cooperative Cancellation

```rust
async fn cancellable_operation() -> Result<i32, Error> {
    // Tokio's own operations are cancellation-safe
    tokio::time::sleep(Duration::from_secs(5)).await;
    Ok(42)
}

#[tokio::main]
async fn main() {
    let handle = tokio::spawn(cancellable_operation());

    // Cancel after 1 second
    tokio::time::sleep(Duration::from_secs(1)).await;
    handle.abort();
    
    // Handle cancellation
    match handle.await {
        Ok(result) => println!("Result: {result:?}"),
        Err(e) if e.is_cancelled() => println!("Task was cancelled"),
        Err(e) => println!("Task failed: {e}"),
    }
}
```

### Cancellation-Safe Code

```rust
use tokio::select;
use std::sync::Arc;
use tokio::sync::Mutex;

// BAD: not cancellation-safe
async fn unsafe_increment(counter: &Mutex<i32>) {
    let mut guard = counter.lock().await;
    // If this future is cancelled here, the lock is held forever
    tokio::time::sleep(Duration::from_secs(1)).await;
    *guard += 1;
}

// GOOD: cancellation-safe
async fn safe_increment(counter: &Mutex<i32>) {
    // Do non-cancellable work first (or use scopeguard)
    tokio::time::sleep(Duration::from_secs(1)).await;
    let mut guard = counter.lock().await;
    *guard += 1;
}

// Use scopeguard for cleanup on cancellation
use scopeguard::defer;

async fn safe_with_cleanup() {
    let resource = acquire_resource().await;
    defer! { release_resource(resource); }
    // If cancelled here, resource is still released
    do_work(resource).await;
}
```

### Timeouts

```rust
use tokio::time::{timeout, Duration};

async fn fetch_with_timeout(url: &str) -> Result<String, Error> {
    match timeout(Duration::from_secs(5), fetch_data(url)).await {
        Ok(result) => result,
        Err(_) => Err(Error::Timeout),
    }
}
```

### Cancellation Tokens

```rust
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() {
    let token = CancellationToken::new();
    let child_token = token.child_token();

    let handle = tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = child_token.cancelled() => {
                    println!("Task cancelled");
                    break;
                }
                _ = tokio::time::sleep(Duration::from_secs(1)) => {
                    println!("Working...");
                }
            }
        }
    });

    tokio::time::sleep(Duration::from_secs(3)).await;
    token.cancel();
    handle.await.unwrap();
}
```

---

## Graceful Shutdown

### Basic Shutdown Pattern

```rust
use tokio::signal;
use tokio::sync::watch;

#[tokio::main]
async fn main() {
    let (shutdown_tx, mut shutdown_rx) = watch::channel(false);
    let mut handles = vec![];

    // Spawn workers
    for i in 0..4 {
        let mut rx = shutdown_rx.clone();
        handles.push(tokio::spawn(async move {
            worker(i, &mut rx).await;
        }));
    }

    // Wait for shutdown signal
    signal::ctrl_c().await.unwrap();
    println!("Shutting down...");
    shutdown_tx.send(true).unwrap();

    // Wait for all workers
    for h in handles {
        h.await.unwrap();
    }
    println!("All workers stopped");
}

async fn worker(id: usize, shutdown_rx: &mut watch::Receiver<bool>) {
    loop {
        tokio::select! {
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() {
                    println!("Worker {id} shutting down");
                    break;
                }
            }
            _ = tokio::time::sleep(Duration::from_secs(1)) => {
                println!("Worker {id} working...");
            }
        }
    }
}
```

### Graceful HTTP Server Shutdown

```rust
use axum::{Router, routing::get};
use tokio::signal;

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(|| async { "Hello" }));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}
```

### Draining Work on Shutdown

```rust
use tokio::sync::mpsc;
use std::sync::Arc;

async fn draining_shutdown() {
    let (tx, mut rx) = mpsc::channel::<Job>(100);
    let running = Arc::new(std::sync::atomic::AtomicBool::new(true));

    let r = running.clone();
    let worker = tokio::spawn(async move {
        while let Some(job) = rx.recv().await {
            process_job(job).await;
        }
        r.store(false, std::sync::atomic::Ordering::Relaxed);
    });

    // Send shutdown
    drop(tx); // Signal no more work
    worker.await.unwrap();
}
```

---

## Common Async Mistakes

### 1. Blocking the Runtime

```rust
// WRONG: blocks the entire worker thread
async fn handle_request() {
    std::thread::sleep(Duration::from_secs(5)); // Bad!
}

// RIGHT: use tokio::time::sleep
async fn handle_request() {
    tokio::time::sleep(Duration::from_secs(5)).await; // Yields to runtime
}

// RIGHT: for CPU-bound work, use spawn_blocking
async fn handle_cpu_intensive() {
    tokio::task::spawn_blocking(|| {
        heavy_computation();
    }).await.unwrap();
}
```

### 2. Holding Mutex Across .await

```rust
// WRONG: holding mutex guard across suspend point
async fn bad_update(counter: &tokio::sync::Mutex<i32>) {
    let mut guard = counter.lock().await;
    *guard += 1;
    some_operation().await; // DANGER: guard held while suspended
    *guard += 1;
}

// RIGHT: minimize lock scope
async fn good_update(counter: &tokio::sync::Mutex<i32>) {
    {
        let mut guard = counter.lock().await;
        *guard += 1;
    } // guard dropped here
    some_operation().await;
    {
        let mut guard = counter.lock().await;
        *guard += 1;
    }
}
```

### 3. Async Mutex vs std::sync::Mutex

```rust
use std::sync::Mutex;

// For short-duration locking where contention is minimal:
async fn use_std_mutex(data: &Mutex<Vec<i32>>) {
    // std::sync::Mutex::lock() blocks the thread
    // This is fine if the lock is held for nanoseconds
    // and contention is rare
    let guard = data.lock().unwrap();
    guard.push(42);
}

// For long-held locks or high contention in async code:
use tokio::sync::Mutex;

async fn use_tokio_mutex(data: &tokio::sync::Mutex<Vec<i32>>) {
    let mut guard = data.lock().await;
    guard.push(42);
    some_operation().await; // OK: we're holding a tokio mutex
}
```

### 4. Not Using `tokio::select!` Correctly

```rust
// WRONG: polling sequentially
async fn bad_select(rx1: &mut Receiver, rx2: &mut Receiver) {
    loop {
        let msg1 = rx1.recv().await; // waits for rx1
        if let Some(msg) = msg1 {
            handle(msg);
        }
        let msg2 = rx2.recv().await; // only polls rx2 after rx1
        if let Some(msg) = msg2 {
            handle(msg);
        }
    }
}

// RIGHT: polling concurrently
async fn good_select(rx1: &mut Receiver, rx2: &mut Receiver) {
    loop {
        tokio::select! {
            Some(msg) = rx1.recv() => handle(msg),
            Some(msg) = rx2.recv() => handle(msg),
        }
    }
}
```

### 5. Large Futures on the Stack

```rust
// WRONG: big future on stack
async fn bad_example() {
    let big = [0u8; 1024 * 1024]; // This lives in the state machine
    tokio::time::sleep(Duration::from_secs(1)).await;
    println!("{}", big[0]);
}

// RIGHT: box the future or move big data to heap
async fn good_example() {
    let big = Box::new([0u8; 1024 * 1024]);
    tokio::time::sleep(Duration::from_secs(1)).await;
    println!("{}", big[0]);
}

// Or use Box::pin for recursive futures
fn recursive() -> Pin<Box<dyn Future<Output = ()>>> {
    Box::pin(async {
        // recursive call
        recursive().await;
    })
}
```

### 6. Forgetting to Handle Task Panics

```rust
// WRONG: ignoring JoinHandle
tokio::spawn(async { /* might panic */ });
// If panic: task error is silently swallowed

// RIGHT: handle the JoinHandle
let handle = tokio::spawn(async { /* might panic */ });
match handle.await {
    Ok(val) => println!("Success: {val:?}"),
    Err(e) => {
        if e.is_panic() {
            // Resume the panic in this task
            std::panic::resume_unwind(e.into_panic());
        }
    }
}
```

### 7. Using `spawn_blocking` for Everything

```rust
// WRONG: small I/O operations don't need spawn_blocking
async fn read_small_file_bad() {
    tokio::task::spawn_blocking(|| {
        std::fs::read_to_string("small.txt")
    }).await.unwrap()
}

// RIGHT: tokio::fs::read_to_string is already async
async fn read_small_file_good() {
    tokio::fs::read_to_string("small.txt").await.unwrap()
}

// Note: tokio::fs uses spawn_blocking internally for large operations
// but has optimized paths for small reads
```

### 8. Not Implementing Instrumentation

```rust
// WRONG: no visibility
async fn process_user(user_id: u32) {
    do_work().await;
}

// RIGHT: instrumented
#[tracing::instrument(skip(pool))]
async fn process_user(pool: &sqlx::PgPool, user_id: u32) -> Result<(), Error> {
    info!("Starting user processing");
    do_work(pool).await?;
    info!("User processing complete");
    Ok(())
}
```

---

## Quick Reference

| Task | Tool | Code |
|------|------|------|
| Spawn concurrent task | `tokio::spawn` | `tokio::spawn(async { ... })` |
| Run blocking code | `spawn_blocking` | `tokio::task::spawn_blocking(|| { ... })` |
| One-shot channel | `oneshot` | `let (tx, rx) = oneshot::channel()` |
| Multi-producer | `mpsc` | `let (tx, rx) = mpsc::channel(100)` |
| Fan-out | `broadcast` | `let (tx, _) = broadcast::channel(16)` |
| State watcher | `watch` | `let (tx, rx) = watch::channel(state)` |
| First completion | `select!` | `select! { biased; res1 = fut1 => ..., res2 = fut2 => ... }` |
| All completions | `join!` | `let (r1, r2) = join!(fut1, fut2)` |
| Concurrency limit | `Semaphore` | `Semaphore::new(limit)` |
| Timeout | `timeout` | `timeout(dur, future)` |
| Cancel token | `CancellationToken` | `token.cancel()` |
| Per-task tracing | `instrument` | `#[tracing::instrument]` |

---

*Async Rust is powerful but demands respect for its rules. Never block, always handle cancellation, and instrument everything. Your future self will thank you.*
