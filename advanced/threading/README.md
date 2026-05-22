# Threading in Rust

## Module Overview

This module covers OS-level threading in Rust. While async programming handles I/O-bound concurrency efficiently, OS threads are the right tool for CPU-bound parallelism. Rust's thread primitives (`std::thread`) provide safe, lightweight access to OS threads, with compile-time guarantees against data races through the `Send` and `Sync` traits.

## Theory

### OS Threads vs Async Tasks

| Aspect | OS Threads | Async Tasks |
|--------|-----------|-------------|
| Scheduling | Preemptive (OS kernel) | Cooperative (runtime) |
| Memory per unit | ~8MB stack | ~few KB |
| Creation cost | Expensive (syscall) | Cheap (allocation) |
| CPU-bound work | Excellent | Poor (blocks worker) |
| I/O-bound work | Decent (C10K limit) | Excellent (C10M+) |
| True parallelism | Yes | No (single-threaded runtime) |

### Creating Threads

```rust
use std::thread;
use std::time::Duration;

let handle = thread::spawn(|| {
    for i in 1..10 {
        println!("Child thread: {i}");
        thread::sleep(Duration::from_millis(10));
    }
});

// Wait for the child thread to finish
handle.join().unwrap();
```

### Move Closures

When sharing data with threads, ownership must be transferred using `move`:

```rust
use std::thread;

let data = vec![1, 2, 3, 4, 5];

// The `move` keyword moves `data` into the closure
let handle = thread::spawn(move || {
    println!("Data: {data:?}");
}); // data is now owned by the thread

handle.join().unwrap();
// println!("{data:?}"); // ERROR: data has been moved
```

### Scoped Threads (std::thread::scope)

Scoped threads allow borrowing data across threads without `Arc`. The scope waits for all threads to exit before returning:

```rust
use std::thread;

let numbers = vec![1, 2, 3, 4, 5];

thread::scope(|s| {
    // Borrow numbers from the enclosing scope
    s.spawn(|| {
        println!("Length: {}", numbers.len());
    });
    s.spawn(|| {
        for n in &numbers {
            println!("{n}");
        }
    });
}); // All threads joined here, numbers is available again

println!("Still have numbers: {numbers:?}");
// No Arc needed — borrow checker guarantees safety via scope lifetime
```

### Thread Pools with rayon

For parallel computation on collections, `rayon` provides work-stealing thread pools:

```rust
use rayon::prelude::*;

let numbers: Vec<u64> = (0..1_000_000).collect();

// Sequential (single-thread)
let sum: u64 = numbers.iter().sum();

// Parallel (multi-thread, work-stealing)
let sum: u64 = numbers.par_iter().sum();

// Parallel map
let squares: Vec<u64> = numbers.par_iter().map(|x| x * x).collect();
```

### Thread Naming and Stack Size

```rust
let builder = thread::Builder::new()
    .name("worker-pool-1".into())
    .stack_size(4 * 1024 * 1024) // 4MB stack
    .spawn(|| {
        // thread body
    })
    .unwrap();
```

### Send and Sync

These marker traits are Rust's thread-safety foundation:

- **`Send`** — A type is `Send` if ownership can be transferred across threads. Almost every type is `Send`, except `Rc`, raw pointers, and some `Cell` types.
- **`Sync`** — A type is `Sync` if a shared reference `&T` can be shared across threads. Types like `Mutex<T>`, `Arc<T>`, and `AtomicBool` are `Sync`.

```rust
use std::rc::Rc;

fn is_send<T: Send>() {}
fn is_sync<T: Sync>() {}

is_send::<String>();          // ✅
is_send::<Rc<String>>();      // ❌ Rc is not Send

is_sync::<Mutex<String>>();   // ✅
is_sync::<Cell<String>>();    // ❌ Cell is not Sync
```

### Thread Parking

`thread::park()` allows a thread to block until another thread calls `unpark()`:

```rust
use std::thread;
use std::time::Duration;

let parked_thread = thread::spawn(|| {
    println!("Parking...");
    thread::park(); // blocks until unparked
    println!("Resumed!");
});

thread::sleep(Duration::from_millis(100));
parked_thread.thread().unpark(); // wake the parked thread
parked_thread.join().unwrap();
```

## Common Mistakes

1. **Threads outliving borrowed data** — The compiler prevents this with lifetimes. Use `move` closures or scoped threads to satisfy the borrow checker.
2. **Too many threads** — Each thread has an ~8MB stack, so 1000 threads use ~8GB of memory. Use a thread pool for many tasks.
3. **Catching panics** — Thread panics propagate to `join()`. Always check `Result` from `join()`.
4. **Thread::spawn in libraries** — Spawning threads in libraries is often surprising. Accept a thread pool or executor from the caller instead.

## Related Modules

- **channels** — Message passing between threads
- **arc_mutex** — Shared state with Arc<Mutex<T>>
- **atomics** — Lock-free thread synchronization
- **async_tokio** — Async tasks as alternatives to threads
- **exerciseers** — Multi-threaded exercise problems

## Learning Outcomes

- Create and join OS threads in Rust
- Use `move` closures to transfer data to threads
- Use scoped threads (`thread::scope`) for borrowing
- Parallelize computations with `rayon`
- Understand `Send` and `Sync` for thread safety
- Manage thread lifecycle (spawn, park, join)

## Interview Questions

1. What is the difference between `thread::spawn` and `thread::scope`?
2. Why does `Rc<T>` implement `!Send`? How does this prevent bugs?
3. What are `Send` and `Sync`? Can you implement them for your own types?
4. How does `rayon` achieve work-stealing in parallel iterators?
5. What is a thread panic's behavior — how does it affect other threads?
6. Can two threads share a `Vec` without a `Mutex`? How?
7. What is the default stack size of a Rust thread? How do you change it?

## Keywords

`std::thread`, `spawn`, `join`, `thread::scope`, `scoped threads`, `move closure`, `rayon`, `par_iter`, `Send`, `Sync`, `thread pool`, `work-stealing`, `parallelism`, `concurrency`, `thread parking`, `thread::park`, `unpark`, `thread::Builder`, `stack size`, `thread name`, `panic`, `JoinHandle`
