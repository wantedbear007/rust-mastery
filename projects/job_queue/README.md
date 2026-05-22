# Job Queue

A persistent, scheduled job queue implementing the producer-consumer pattern with retry logic, persistence, and scheduling capabilities. This project teaches building reliable background job processing systems in Rust.

## Overview

This project implements a job queue that decouples task production from task execution using a persistent queue. Producers enqueue jobs with associated data and scheduling information; consumers (workers) pick up jobs and execute them asynchronously. The queue supports job retries with exponential backoff, delayed/scheduled execution, persistence to disk for crash recovery, and priority-based ordering. This pattern is essential for building resilient distributed systems and is the foundation of tools like Celery (Python), Sidekiq (Ruby), and Bull (Node.js).

## Architecture

```
src/
├── main.rs      — Queue implementation, job types, producer, consumer, persistence
```

**Planned module structure** (as the project requires implementation):
- `job.rs` — Job enum/struct with id, type, payload, status, retry count, schedule time
- `queue.rs` — JobQueue: enqueue, dequeue, acknowledge, requeue operations
- `worker.rs` — Worker task: polls queue, executes jobs, handles failures
- `storage.rs` — Persistence backend (JSON file or SQLite)
- `scheduler.rs` — Scheduled/delayed job dispatch logic

**Job Lifecycle**:
1. Producer calls `queue.enqueue(job)` → job is stored with status `Pending`
2. If the job has a `scheduled_at` in the future, it stays in `Scheduled` state
3. A scheduler task checks for `Scheduled` jobs whose time has arrived and moves them to `Pending`
4. Worker polls for `Pending` jobs, claims one (status → `Running`)
5. Worker executes the job's handler function
6. On success: job status → `Completed`, job is archived or removed
7. On failure: if retries remain, job is requeued with exponential backoff delay (status → `Retrying`)
8. After max retries: job status → `Failed`, logged for manual inspection

## How to Run

```bash
cargo run -p job-queue
```

## API Documentation

### Planned Public API

```rust
use job_queue::{JobQueue, Job, JobConfig, RetryPolicy};

#[derive(Serialize, Deserialize)]
struct EmailPayload {
    to: String,
    subject: String,
    body: String,
}

// Create a queue with persistence
let mut queue = JobQueue::new(JobConfig {
    storage_path: "jobs.json".into(),
    max_retries: 3,
    retry_delay_secs: 60,
    poll_interval_ms: 1000,
});

// Enqueue a job
queue.enqueue(Job::new("send_email", EmailPayload {
    to: "user@example.com".into(),
    subject: "Welcome!".into(),
    body: "Thanks for joining...".into(),
}))?;

// Enqueue with scheduling
queue.enqueue_scheduled(
    Job::new("send_reminder", payload),
    chrono::Utc::now() + chrono::Duration::hours(24),
)?;

// Register a handler
queue.register_handler("send_email", |payload: EmailPayload| {
    send_email(payload.to, payload.subject, payload.body)
});

// Start processing (blocking)
queue.run()?;
```

### Job Struct Fields

| Field           | Type                        | Description                          |
|-----------------|-----------------------------|--------------------------------------|
| `id`            | `Uuid`                      | Unique job identifier                |
| `job_type`      | `String`                    | Logical type routing to handler      |
| `payload`       | `serde_json::Value`         | Job-specific data                    |
| `status`        | `JobStatus`                 | Pending, Scheduled, Running, etc.    |
| `priority`      | `i8`                        | Higher = more urgent (default: 0)    |
| `max_retries`   | `u32`                       | Max retry attempts (default: 3)      |
| `retry_count`   | `u32`                       | Current retry attempt                |
| `scheduled_at`  | `Option<DateTime<Utc>>`     | When to execute (None = immediate)   |
| `created_at`    | `DateTime<Utc>`             | Job creation timestamp               |
| `next_retry_at` | `Option<DateTime<Utc>>`     | When to retry after failure          |

## File Structure

```
job_queue/
├── Cargo.toml    — Tokio, serde, serde_json, uuid, chrono, tracing, anyhow, thiserror
└── src/
    └── main.rs   — Job types, queue logic, worker loop, persistence, scheduling, retries
```

## Key Rust Concepts Demonstrated

- **Producer-Consumer Pattern**: Decoupling job submission from execution via a shared queue
- **Tokio Tasks**: Worker tasks polling the queue concurrently for job execution
- **Serde Polymorphism**: Type-erased job payloads with `serde_json::Value` and typed deserialization
- **Retry with Exponential Backoff**: Calculating increasing delays between retry attempts
- **Job Scheduling**: Comparing timestamps to determine when scheduled jobs become ready
- **File Persistence**: Saving/loading the queue state with `serde_json` for crash recovery
- **Priority Queue Ordering**: Sorting and selecting jobs by priority and creation time
- **Status State Machine**: Modeling job lifecycle transitions (Pending → Running → Completed/Failed)
- **Error Handling with thiserror**: Typed job processing errors with retry classification
- **Handler Registration**: Runtime dispatch of jobs to registered handler functions
- **Graceful Shutdown**: Draining in-flight jobs before stopping workers

## Learning Outcomes

After completing this project, you will be able to:
- Implement the producer-consumer pattern with a persistent job queue
- Handle job retries with exponential backoff and max-retry limits
- Schedule jobs for future execution with precise timing
- Persist queue state to disk for crash recovery
- Design job status state machines with clean transitions
- Register and dispatch typed job handlers at runtime
- Implement priority-based job ordering
- Build resilient background processing systems
- Test job queues with concurrent producers and consumers

## Extension Ideas

- Add a PostgreSQL or SQLite backend for durable queue storage
- Implement job dependencies (job must complete before dependents run)
- Add recurring/cron-style job scheduling
- Implement job batching (process N jobs together)
- Add a dead letter queue for jobs that exceed max retries
- Implement distributed queues with multiple queue servers
- Add webhook callbacks on job completion or failure
- Implement job progress tracking and reporting
- Add a dashboard UI for monitoring queue status
- Implement job cancellation by ID

## Troubleshooting

| Problem                          | Solution                                               |
|----------------------------------|--------------------------------------------------------|
| Jobs not executing               | Ensure `run()` or worker polling is active             |
| Scheduled jobs never fire        | Check scheduler loop is running and comparing UTC      |
| Queue file corruption            | Implement atomic writes or use a database backend      |
| Jobs stuck in Running state      | Add a heartbeat/timeout to detect stalled workers      |
| Handlers not found               | Verify job_type string matches registered handler      |
| High memory with many jobs       | Implement pagination or archiving of completed jobs    |

## Keywords

job queue, producer-consumer, background jobs, task queue, scheduling, retry logic, exponential backoff, persistence, serde, priority queue, worker, task processing, deferred execution, cron, batch processing, Celery, Sidekiq, job scheduler, queuing system

## Related Modules

Complete these before starting this project:
- **advanced/async_tokio** — Async execution for worker tasks
- **advanced/channels** — mpsc channels for job distribution
- **advanced/database** — Persistence with SQLite (optional extension)
- **projects/worker_pool** — Worker thread management and execution
- **projects/cli_todo_app** — File-based persistence patterns
