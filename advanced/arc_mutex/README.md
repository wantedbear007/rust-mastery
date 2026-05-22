# Arc, Mutex, and Shared-State Concurrency

## Module Overview

This module covers Rust's approach to shared-state concurrency through atomic reference counting (`Arc`) and mutual exclusion (`Mutex`). Unlike languages with garbage collectors, Rust enforces memory safety at compile time even across threads. `Arc` provides thread-safe reference counting, while `Mutex` ensures mutually exclusive access to shared data. Together they form the foundation for safe shared mutable state in concurrent programs.

## Theory

### The Problem: Shared Mutable State

When multiple threads need to read and modify the same data, you face three challenges:

1. **Data races** — Two threads writing simultaneously without synchronization
2. **Memory reclamation** — Ensuring memory isn't freed while another thread holds a reference
3. **Deadlocks** — Circular waiting between threads holding locks

Rust's type system prevents data races at compile time through `Send` and `Sync`. A type is `Send` if ownership can be transferred across threads. A type is `Sync` if a shared reference (`&T`) can be sent across threads. `Mutex<T>` is `Sync` because it enforces exclusive access at runtime. `Arc<T>` is `Send` and `Sync` when `T: Send + Sync`.

### Arc (Atomic Reference Counting)

`Arc` is the thread-safe counterpart to `Rc`. It uses atomic operations to track the reference count, meaning incrementing and decrementing the count is safe across threads. When the count reaches zero, the inner value is dropped automatically.

```rust
use std::sync::Arc;

let data = Arc::new(vec![1, 2, 3]);
let shared = Arc::clone(&data); // increments the ref count atomically
// data and shared point to the same heap allocation
```

`Arc::clone` is cheap — it only increments a counter. The data itself is not copied.

### Mutex (Mutual Exclusion)

`Mutex` ensures that only one thread accesses the data at any time. The lock is acquired by calling `.lock()`, which returns a `MutexGuard` that dereferences to the inner data. The lock is released automatically when the guard is dropped.

```rust
use std::sync::Mutex;

let counter = Mutex::new(0);
let mut guard = counter.lock().unwrap();
*guard += 1;
// guard is dropped here, releasing the lock
```

### Combining Arc and Mutex

The most common pattern for shared mutable state across threads:

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));
let mut handles = vec![];

for _ in 0..10 {
    let counter = Arc::clone(&counter);
    handles.push(thread::spawn(move || {
        let mut num = counter.lock().unwrap();
        *num += 1;
    }));
}

for handle in handles {
    handle.join().unwrap();
}

println!("Result: {}", *counter.lock().unwrap());
```

## Rust-Specific Implementation Details

### Mutex Poisoning

When a thread panics while holding a `Mutex` lock, the mutex becomes **poisoned**. Any subsequent attempt to lock it will return an `Err(PoisonError)`. This prevents other threads from accessing potentially corrupted data.

```rust
use std::sync::Mutex;

let m = Mutex::new(0);
let guard = m.lock().unwrap();
panic!("oh no!"); // m is now poisoned
// drop(guard) never runs, so the lock is not released cleanly
```

You can recover from poisoning with `into_inner()` on the `PoisonError`.

### parking_lot::Mutex

The standard library's `Mutex` can be slow. The `parking_lot` crate offers a faster alternative with a smaller memory footprint, no poisoning, and const constructors.

```rust
use parking_lot::Mutex;

let m = Mutex::new(0);
let mut guard = m.lock(); // returns a guard directly, no Result
*guard += 1;
```

Key differences from `std::sync::Mutex`:
- No poisoning mechanism
- `lock()` returns the guard directly (not `Result`)
- ~3-5x faster on contended workloads
- Smaller memory footprint (1 word vs ~5 words)

### RwLock

`RwLock` allows multiple readers OR a single writer. Use it when reads vastly outnumber writes.

```rust
use std::sync::RwLock;

let data = RwLock::new(vec![1, 2, 3]);
{
    let read = data.read().unwrap(); // multiple readers allowed
    println!("{:?}", *read);
}
{
    let mut write = data.write().unwrap(); // exclusive access
    write.push(4);
}
```

### DashMap

`DashMap` is a concurrent hash map that shards its internal storage across many locks, providing fine-grained concurrency.

```rust
use dashmap::DashMap;

let map = DashMap::new();
map.insert("key", 42);
let val = map.get("key").map(|v| *v);
```

## Common Mistakes and Pitfalls

1. **Deadlock with multiple mutexes** — Always acquire locks in a consistent order, or use `try_lock`.
2. **Holding a MutexGuard across .await** — Doing this in async code will cause deadlocks. Never hold a mutex lock across an await point.
3. **Forgetting Arc::clone** — You cannot move `Arc` into a closure without cloning first.
4. **Locking in hot paths** — Mutex contention kills performance. Consider `RwLock` for read-heavy workloads or lock-free data structures.

## When to Use

- `Arc<Mutex<T>>` — Shared mutable state accessed by many threads
- `Arc<RwLock<T>>` — Read-heavy concurrent access
- `Arc<parking_lot::Mutex<T>>` — Performance-critical paths
- `DashMap` — Concurrent hash map access

## Related Modules

- **threading** — OS threads, scoped threads, thread pools
- **channels** — Message passing as an alternative to shared state
- **atomics** — Lock-free, lower-level concurrent primitives
- **async_tokio** — Async equivalents of synchronization primitives

## Learning Outcomes

- Understand `Send` and `Sync` traits and their role in thread safety
- Use `Arc` for thread-safe reference counting
- Use `Mutex` and `RwLock` for shared mutable state
- Understand mutex poisoning and how to handle it
- Know when to use `parking_lot::Mutex` vs `std::sync::Mutex`
- Recognize deadlock scenarios and how to avoid them

## Interview Questions

1. What is the difference between `Rc` and `Arc`? When would you use each?
2. Explain mutex poisoning. How do you recover from it?
3. What are `Send` and `Sync`? Can you have a type that is `Send` but not `Sync`?
4. How does `RwLock` differ from `Mutex`? When would you choose one over the other?
5. What is the cost of `Arc::clone`? Is it safe to call from multiple threads?
6. How does `parking_lot::Mutex` differ from `std::sync::Mutex`?
7. What happens if a thread holding a `Mutex` lock panics?

## Keywords

`Arc`, `Mutex`, `RwLock`, `parking_lot`, `DashMap`, `Send`, `Sync`, `MutexGuard`, `PoisonError`, `atomic reference counting`, `shared state`, `lock`, `deadlock`, `concurrent HashMap`, `thread safety`, `lock poisoning`, `TryLock`
