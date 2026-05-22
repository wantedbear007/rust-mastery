# Worker Pool

A generic, reusable worker pool implementation that manages a configurable number of concurrent workers, supports job scheduling, graceful shutdown, and backpressure handling. This project teaches concurrent task execution patterns in Rust.

## Overview

This project implements a thread pool abstraction that allows efficient parallel execution of tasks. Unlike spawning a new thread or task for each unit of work (which can lead to unbounded resource usage), a worker pool maintains a fixed number of workers that pull jobs from a shared queue. This pattern is fundamental to building scalable systems and is used in web servers, database connection pools, and background job processors. The implementation covers work stealing, backpressure via bounded channels, graceful shutdown with pending job completion, and configurable concurrency.

## Architecture

```
src/
├── main.rs      — Pool implementation, worker management, job scheduling, shutdown
```

**Planned module structure** (as the project requires implementation):
- `pool.rs` — WorkerPool struct with spawn, execute, shutdown methods
- `worker.rs` — Worker lifecycle: job processing loop, shutdown signal handling
- `job.rs` — Job trait definition and type-erased job storage
- `queue.rs` — Bounded work queue with backpressure

**Threading Model**:
- `WorkerPool` holds a sender to a bounded channel and a collection of worker join handles
- Workers are Tokio tasks (or `std::thread` spawns) that loop, waiting for jobs from the channel
- When a job is submitted via `pool.execute()`, it's sent through the channel
- An idle worker receives the job and executes it
- If all workers are busy and the channel is full, the sender experiences backpressure (awaits or blocks)
- On `shutdown()`, a signal is broadcast to all workers, they finish their current job and exit

## How to Run

```bash
cargo run -p worker-pool
```

## API Documentation

### Planned Public API

```rust
// Create a pool with 4 worker tasks
let pool = WorkerPool::new(4);

// Execute a closure on the pool
pool.execute(|| {
    println!("Working on job!");
});

// Execute an async task
pool.spawn(async {
    do_work().await;
}).await;

// Gracefully shut down, waiting for pending jobs
pool.shutdown().await;

// Create with custom configuration
let config = PoolConfig {
    min_workers: 2,
    max_workers: 10,
    queue_size: 100,
    keep_alive: Duration::from_secs(60),
};
let elastic_pool = ElasticPool::new(config);
```

### Configuration Options

| Parameter      | Type           | Default | Description                        |
|----------------|----------------|---------|------------------------------------|
| `min_workers`  | `usize`        | 4       | Minimum number of workers          |
| `max_workers`  | `usize`        | `min_workers` | Maximum workers for elastic pools |
| `queue_size`   | `usize`        | 256     | Capacity of the bounded job queue  |
| `keep_alive`   | `Duration`     | 60s     | Idle time before scaling down      |
| `job_timeout`  | `Option<Duration>` | None | Max execution time per job        |

## File Structure

```
worker_pool/
├── Cargo.toml    — Tokio, tracing, uuid, chrono, anyhow
└── src/
    └── main.rs   — Pool types, worker lifecycle, job queue, graceful shutdown
```

## Key Rust Concepts Demonstrated

- **Bounded Channels**: Using `mpsc::bounded` for backpressure between producers and consumers
- **Task Spawning**: Spawning Tokio tasks as workers that process jobs concurrently
- **Graceful Shutdown**: Coordinating worker exit with signals, joining all workers
- **Job Type Erasure**: Storing heterogeneous jobs using `Box<dyn FnOnce + Send>` or async alternatives
- **Backpressure**: Bounded channels block producers when queue is full, preventing resource exhaustion
- **Clone + Send + Sync**: Ensuring job closures meet the required trait bounds for concurrent execution
- **JoinHandle**: Tracking spawned workers and awaiting their completion
- **Atomic Operations**: Using `AtomicBool` or `AtomicUsize` for status flags and counters
- **Work Stealing**: Optional extension where idle workers steal from busy workers' queues
- **Scaling Policies**: Dynamic worker count based on queue depth (elastic pool pattern)
- **Timeout Handling**: Cancelling jobs that exceed execution time limits

## Learning Outcomes

After completing this project, you will be able to:
- Design and implement configurable worker pool abstractions
- Use bounded channels for backpressure-aware work distribution
- Implement graceful shutdown patterns for concurrent workers
- Handle type-erased job execution with trait objects
- Build elastic thread pools with dynamic scaling
- Coordinate multiple concurrent tasks with synchronization primitives
- Monitor worker health and implement recovery mechanisms
- Apply the producer-consumer pattern in concurrent systems

## Extension Ideas

- Implement work stealing for better load distribution across workers
- Add priority queuing so high-priority jobs execute first
- Implement job result collection with a future-based API
- Add worker health monitoring and automatic restart of failed workers
- Implement a delayed/scheduled job execution queue
- Add metrics collection (jobs completed, avg wait time, worker utilization)
- Support cancelation of queued jobs by ID
- Implement a `ThreadPool` variant using OS threads instead of Tokio tasks
- Add named workers with structured logging per worker

## Troubleshooting

| Problem                          | Solution                                               |
|----------------------------------|--------------------------------------------------------|
| Pool hangs on shutdown           | Ensure workers receive the shutdown signal and break   |
| Jobs not executing               | Check workers are spawned and channel is not dropped   |
| Out of memory                    | Reduce `queue_size` or add backpressure handling       |
| Deadlock in job execution        | Jobs should not submit to the same pool (re-entrancy)  |
| Worker panics crash the pool    | Use `catch_unwind` in the worker loop for recovery     |
| Slow consumers                  | Increase worker count or optimize job processing speed |

## Keywords

worker pool, thread pool, Tokio, concurrent execution, backpressure, bounded channels, mpsc, graceful shutdown, job queue, producer-consumer, work stealing, elastic scaling, task scheduling, JoinHandle, concurrency control, resource management, parallelism

## Related Modules

Complete these before starting this project:
- **advanced/threading** — Thread management and concurrent execution
- **advanced/channels** — mpsc channels and inter-task communication
- **advanced/arc_mutex** — Shared state and synchronization
- **advanced/async_tokio** — Tokio task spawning and async execution
- **projects/job_queue** — Job scheduling and retry logic (concurrent)
