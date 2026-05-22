// ============================================================================
// Advanced Async Rust with Tokio
// ============================================================================
//
// This module demonstrates the fundamental concepts of async programming in Rust
// using the Tokio runtime. Async programming allows us to write code that
// performs non-blocking I/O operations efficiently.
//
// ## How the Async Runtime Works (Conceptual)
//
//   Thread Pool (worker threads)
//   ┌────────────────────────────────────────────────┐
//   │  ┌──────┐  ┌──────┐  ┌──────┐    ┌──────┐     │
//   │  │  W1  │  │  W2  │  │  W3  │ ...│  Wn  │     │
//   │  └──┬───┘  └──┬───┘  └──┬───┘    └──┬───┘     │
//   │     │          │          │           │         │
//   │     └──────────┴──────────┴───────────┘         │
//   │                    │                            │
//   │              ┌─────▼──────┐                     │
//   │              │  Task Queue│                     │
//   │              │ (run queue)│                     │
//   │              └─────┬──────┘                     │
//   │                    │                            │
//   │              ┌─────▼──────┐                     │
//   │              │    I/O     │                     │
//   │              │  Reactor   │                     │
//   │              │   (epoll/  │                     │
//   │              │  kqueue/   │                     │
//   │              │   IOCP)    │                     │
//   │              └────────────┘                     │
//   └────────────────────────────────────────────────┘
//
// ## Cooperative Scheduling
//
// Unlike OS threads (preemptively scheduled by the kernel), async tasks in Rust
// are cooperatively scheduled. This means:
//
// - A task runs until it voluntarily yields control at a .await point
// - No task can be interrupted mid-execution by the runtime
// - This is why blocking in an async task blocks the entire worker thread
//
// ## What happens at .await points
//
// When you write `something.await`:
// 1. The current function returns a Future
// 2. The state machine advances to the next state
// 3. If the inner future is Ready, execution continues
// 4. If the inner future is Pending, control returns to the runtime
// 5. The runtime parks the task and picks another task to run
// 6. When the I/O completes, the reactor wakes the task
// 7. The task is placed back on the run queue
//
// ## Task Stealing
//
// Tokio uses a work-stealing scheduler:
// - Each worker thread has its own local run queue
// - When a thread's queue is empty, it steals tasks from other threads
// - This provides good load balancing without a global lock

use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tokio::time::{sleep, timeout};

// A simple async function.
// The async keyword transforms this into a function that returns a Future.
// The Future doesn't actually do anything until it's awaited.
async fn greet(name: &str) -> String {
    // When we call .await, the runtime can pause this function
    // and do other work instead of blocking a thread.
    // sleep here yields to the runtime - no thread is blocked.
    sleep(Duration::from_millis(100)).await;
    format!("Hello, {name}!")
}

// Demonstrates the difference between concurrent execution
// (interleaving) and parallel execution (simultaneous).
async fn demonstrate_concurrency_not_parallelism() {
    println!();
    println!("═══ Concurrency vs Parallelism ═══");
    println!("Async tasks are CONCURRENT but not necessarily PARALLEL.");
    println!("Concurrency: multiple tasks making progress (interleaved).");
    println!("Parallelism: multiple tasks running simultaneously (needs multi-core).");
    println!("Async in a single-threaded runtime gives concurrency, not parallelism.");
    println!("Tokio's multi-thread runtime can provide parallelism too.");
}

// Demonstrates the basic use of tokio::spawn for creating tasks.
// Spawned tasks run concurrently on the Tokio runtime.
async fn demonstrate_spawn() {
    println!();
    println!("═══ tokio::spawn (Tasks) ═══");

    // tokio::spawn takes a Future and returns a JoinHandle.
    // The spawned task runs on the Tokio runtime's thread pool.
    let handle = tokio::spawn(async {
        // This closure is a Future that runs concurrently.
        sleep(Duration::from_millis(50)).await;
        "Hello from a spawned task!"
    });

    // .await on the JoinHandle waits for the task to complete.
    match handle.await {
        Ok(result) => println!("Spawned task returned: {result}"),
        Err(e) => eprintln!("Task failed: {e}"),
    }

    // Spawning multiple tasks
    let mut handles = Vec::new();
    for i in 0..5 {
        handles.push(tokio::spawn(async move {
            sleep(Duration::from_millis(i * 10)).await;
            i
        }));
    }

    // Wait for all tasks and collect results
    let mut results = Vec::new();
    for handle in handles {
        results.push(handle.await.unwrap());
    }
    println!("All spawned tasks completed: {results:?}");
}

// Demonstrates tokio::join! for running multiple futures concurrently
// and waiting for ALL of them to complete.
async fn demonstrate_join() {
    println!();
    println!("═══ tokio::join! (All must complete) ═══");
    println!("join! runs multiple futures CONCURRENTLY and waits for ALL.");
    println!("Like Promise.all in JavaScript.");

    async fn task_a() -> &'static str {
        sleep(Duration::from_millis(100)).await;
        "Task A complete"
    }

    async fn task_b() -> &'static str {
        sleep(Duration::from_millis(150)).await;
        "Task B complete"
    }

    async fn task_c() -> &'static str {
        sleep(Duration::from_millis(50)).await;
        "Task C complete"
    }

    // join! takes multiple futures and returns a tuple of their results.
    // All three run concurrently, and join! completes when ALL are done.
    // Total time: ~150ms (max of the three), NOT 300ms (sum).
    let (a, b, c) = tokio::join!(task_a(), task_b(), task_c());
    println!("join! results: {a}, {b}, {c}");
    println!("Total time is max(task_a, task_b, task_c), not sum!");
}

// Demonstrates tokio::select! for racing multiple futures.
// select! completes when the FIRST future completes.
async fn demonstrate_select() {
    println!();
    println!("═══ tokio::select! (First one wins) ═══");
    println!("select! runs multiple futures and returns when the FIRST completes.");
    println!("The other futures are DROPPED (cancelled).");
    println!("Like Promise.race in JavaScript.");

    let slow = async {
        sleep(Duration::from_millis(200)).await;
        "slow"
    };

    let fast = async {
        sleep(Duration::from_millis(50)).await;
        "fast"
    };

    // select! completes when either slow or fast completes.
    // Since fast takes 50ms and slow takes 200ms, fast wins.
    tokio::select! {
        result = slow => println!("Slow won: {result}"),
        result = fast => println!("Fast won: {result}"),
    }

    println!("select! completed when the fastest future finished.");
    println!("The losing future was cancelled (dropped mid-flight).");
}

// Demonstrates tokio::time::timeout for adding time limits to operations.
async fn demonstrate_timeout() {
    println!();
    println!("═══ tokio::time::timeout ═══");

    let slow_operation = async {
        sleep(Duration::from_secs(5)).await;
        "Operation completed"
    };

    // timeout wraps a future and returns an error if it takes too long.
    match timeout(Duration::from_millis(100), slow_operation).await {
        Ok(result) => println!("Operation succeeded: {result}"),
        Err(_elapsed) => println!("Operation timed out after 100ms!"),
    }
}

// Demonstrates oneshot channels (one-to-one, single value).
async fn demonstrate_oneshot() {
    println!();
    println!("═══ tokio::sync::oneshot ═══");
    println!("oneshot: A channel that sends exactly ONE value from sender to receiver.");

    // Create a oneshot channel
    let (tx, rx) = oneshot::channel::<String>();

    // Spawn a task that sends a value
    tokio::spawn(async move {
        // Simulate some work
        sleep(Duration::from_millis(50)).await;
        // Send the value. If the receiver has been dropped, this returns an error.
        if let Err(_) = tx.send("Hello from oneshot!".to_string()) {
            println!("Receiver dropped before we could send.");
        }
    });

    // Receive the value with a timeout
    match timeout(Duration::from_millis(200), rx).await {
        Ok(Ok(value)) => println!("Received via oneshot: {value}"),
        Ok(Err(_e)) => println!("Sender dropped without sending"),
        Err(_) => println!("Timed out waiting for oneshot message"),
    }
}

// Demonstrates mpsc channels (multiple producer, single consumer).
async fn demonstrate_mpsc() {
    println!();
    println!("═══ tokio::sync::mpsc (Multi-Producer, Single-Consumer) ═══");
    println!("mpsc: Many senders can send to one receiver.");
    println!("Useful for fan-in and worker pool patterns.");

    // Create a bounded channel with capacity 32
    let (tx, mut rx) = mpsc::channel::<u32>(32);

    // Spawn multiple producer tasks
    let mut producers = Vec::new();
    for id in 0..3 {
        let tx_clone = tx.clone();
        producers.push(tokio::spawn(async move {
            for i in 0..5 {
                // Send values. If the channel is full, .await waits for space.
                if tx_clone.send(id * 100 + i).await.is_err() {
                    println!("Producer {id}: receiver dropped");
                    return;
                }
                sleep(Duration::from_millis(10)).await;
            }
        }));
    }

    // Drop the original sender so the receiver knows when all producers are done.
    drop(tx);

    // Consumer: receive values from all producers
    let mut count = 0;
    while let Some(value) = rx.recv().await {
        println!("Consumer received: {value}");
        count += 1;
    }

    println!("Total messages received: {count}");

    // Wait for producers to complete
    for handle in producers {
        handle.await.unwrap();
    }
}

// Demonstrates task cancellation in Tokio.
async fn demonstrate_cancellation() {
    println!();
    println!("═══ Task Cancellation ═══");

    // When a JoinHandle is dropped or select! picks another branch,
    // the task is cancelled. Cancellation happens at .await points.
    let handle = tokio::spawn(async {
        let mut i = 0u64;
        loop {
            // If this task is cancelled (e.g., handle is dropped),
            // this sleep will be interrupted at the next .await.
            sleep(Duration::from_millis(100)).await;
            i += 1;
            println!("Background task iteration {i}");
            if i >= 10 {
                break "finished naturally";
            }
        }
    });

    // Let it run a couple of iterations, then cancel.
    sleep(Duration::from_millis(250)).await;
    println!("Cancelling the background task by dropping its handle...");
    // Dropping the JoinHandle cancels the task.
    // The task will stop at its next .await point.
    drop(handle);
    println!("Task was cancelled at its next .await point.");
    println!("Cancellation is COOPERATIVE - it happens at .await points.");
}

// Demonstrates runtime configuration options.
async fn demonstrate_runtime_config() {
    println!();
    println!("═══ Runtime Configuration ═══");
    println!("Tokio can be configured in several ways:");
    println!();
    println!("1. Multi-thread runtime (default with #[tokio::main]):");
    println!("   - Uses a thread pool (default: one per CPU core)");
    println!("   - Work-stealing scheduler");
    println!("   - Best for mixed workloads");
    println!();
    println!("2. Current-thread runtime:");
    println!("   - Single worker thread");
    println!("   - All tasks run on the same thread");
    println!("   - Better for CPU-bound async tasks");
    println!("   - Use with #[tokio::main(flavor = \"current_thread\")]");
    println!();
    println!("3. Custom configuration:");
    println!("   - Set worker_threads explicitly");
    println!("   - Enable/disable task stealing");
    println!("   - Configure thread names, stack size");
}

// Demonstrates blocking vs non-blocking operations.
async fn demonstrate_blocking_vs_nonblocking() {
    println!();
    println!("═══ Blocking vs Non-Blocking ═══");
    println!("Blocking operations in async tasks are BAD because:");
    println!();
    println!("Async task calls std::thread::sleep(Duration::from_secs(1)):");
    println!("┌─────────────────────────────────────────┐");
    println!("│ Worker Thread                           │");
    println!("│ ┌──────────────────────┐                │");
    println!("│ │ Task A               │                │");
    println!("│ │ sleeps for 1 second  │  ← BLOCKED!   │");
    println!("│ │ (std::thread::sleep) │                │");
    println!("│ └──────────────────────┘                │");
    println!("│                                          │");
    println!("│ Task B, C, D... waiting... No one runs!  │");
    println!("└─────────────────────────────────────────┘");
    println!();
    println!("What happens:");
    println!("- Task A calls std::thread::sleep");
    println!("- The OS blocks the ENTIRE worker thread for 1 second");
    println!("- Tasks B, C, D cannot make progress");
    println!("- This is why you use tokio::time::sleep instead");
    println!();
    println!("tokio::time::sleep(Duration::from_secs(1)).await:");
    println!("┌─────────────────────────────────────────┐");
    println!("│ Worker Thread                           │");
    println!("│ ┌──────────┐                            │");
    println!("│ │ Task A   │                            │");
    println!("│ │ .await   │── yields ──► Task B runs   │");
    println!("│ │ (sleep)  │              │             │");
    println!("│ └──────────┘              │ Task C runs │");
    println!("│                           │ ...         │");
    println!("│ 1 second later:           │ Task B done │");
    println!("│ Task A wakes up and continues           │");
    println!("└─────────────────────────────────────────┘");
    println!();
    println!("Key: tokio::time::sleep returns immediately, yielding the thread.");
    println!("The reactor wakes the task after the timer expires.");

    // If you MUST do blocking work, use tokio::task::spawn_blocking.
    let result = tokio::task::spawn_blocking(|| {
        // This runs on a dedicated blocking thread pool.
        // Safe to call std::thread::sleep or other blocking APIs.
        std::thread::sleep(Duration::from_millis(100));
        42
    })
    .await
    .unwrap();

    println!("spawn_blocking result: {result}");
    println!("Use spawn_blocking for CPU-intensive or blocking operations.");
}

// When async is useful
async fn demonstrate_when_async() {
    println!();
    println!("═══ When to use Async ═══");
    println!("Async is useful for:");
    println!("  ✓ I/O-bound workloads (web servers, database clients)");
    println!("  ✓ Many concurrent connections (10k+ simultaneous tasks)");
    println!("  ✓ Network services (HTTP servers, proxies, chat servers)");
    println!("  ✓ When you need many lightweight tasks (tasks are ~few KB each)");
    println!();
    println!("Async is NOT useful for:");
    println!("  ✗ CPU-bound workloads (use std::thread or rayon)");
    println!("  ✗ Simple scripts with one task");
    println!("  ✗ When you need true parallelism (use threads + async)");
    println!("  ✗ When the overhead of the runtime isn't justified");
    println!();
    println!("Remember: Async gives you CONCURRENCY (many tasks making progress),");
    println!("but not necessarily PARALLELISM (many tasks running simultaneously).");
    println!("For parallelism, combine async with multithreading.");
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    println!("═══ Advanced Async Rust with Tokio ═══");
    println!("This module demonstrates async/await, tasks, and concurrency patterns.");

    demonstrate_concurrency_not_parallelism().await;

    // Await a simple async function
    println!();
    println!("═══ Basic async fn ═══");
    let result = greet("async Rust").await;
    println!("{result}");

    demonstrate_spawn().await;
    demonstrate_join().await;
    demonstrate_select().await;
    demonstrate_timeout().await;
    demonstrate_oneshot().await;
    demonstrate_mpsc().await;
    demonstrate_cancellation().await;
    demonstrate_runtime_config().await;
    demonstrate_blocking_vs_nonblocking().await;
    demonstrate_when_async().await;

    println!();
    println!("═══ Async summary ═══");
    println!("✓ async fn returns a Future");
    println!("✓ .await yields control to the runtime");
    println!("✓ tokio::spawn creates concurrent tasks");
    println!("✓ join! runs multiple futures concurrently, waits for ALL");
    println!("✓ select! runs multiple futures, returns the FIRST");
    println!("✓ time::timeout sets deadlines for operations");
    println!("✓ Channels enable message passing between tasks");
    println!("✓ spawn_blocking for blocking operations");
    println!("✓ Tokio provides work-stealing, multi-thread runtime");
}
