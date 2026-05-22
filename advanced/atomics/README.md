# Atomics and Lock-Free Programming

## Module Overview

This module covers Rust's atomic types and memory ordering. Atomics provide lock-free, thread-safe primitives for building concurrent data structures without the overhead (and deadlock risk) of mutexes. Understanding atomics and memory ordering is essential for writing high-performance concurrent code and implementing lock-free algorithms.

## Theory

### What Are Atomics?

Atomics are special memory locations that support indivisible read-modify-write operations. When one thread writes to an atomic, another thread reading the same atomic will see either the old value or the new value — never a torn/incomplete write. This guarantee holds even without a mutex.

Rust provides `AtomicBool`, `AtomicI8`, `AtomicI16`, `AtomicI32`, `AtomicI64`, `AtomicIsize`, and their unsigned counterparts, plus `AtomicPtr` for raw pointers.

```rust
use std::sync::atomic::{AtomicBool, Ordering};

let flag = AtomicBool::new(false);
flag.store(true, Ordering::SeqCst);
let val = flag.load(Ordering::SeqCst);
```

### Memory Ordering

The hard part of atomics is **memory ordering** — the guarantees about how other memory accesses (non-atomic reads/writes to normal variables) become visible across threads. The ordering parameter controls what the compiler and CPU are allowed to reorder.

Rust provides five orderings, mirroring C++20's `std::memory_order`:

| Ordering | Description |
|----------|-------------|
| `Relaxed` | No ordering constraints. Only guarantees atomicity of the individual operation. |
| `Acquire` | Prevents reordering of subsequent reads before this operation. Used with loads. |
| `Release` | Prevents reordering of prior writes after this operation. Used with stores. |
| `AcqRel` | Combines Acquire and Release. Used with read-modify-write operations. |
| `SeqCst` | Sequentially consistent. Strongest guarantee: all threads see operations in the same total order. |

### Atomic Operations

Each atomic type provides:

- **`load`** — Read the value
- **`store`** — Write the value
- **`swap`** — Write a value and return the previous
- **`compare_exchange`** / **`compare_exchange_weak`** — Conditionally write if current matches expected
- **`fetch_add`**, **`fetch_sub`**, **`fetch_and`**, **`fetch_or`**, **`fetch_xor`** — Atomic math/bitwise operations

```rust
use std::sync::atomic::{AtomicU64, Ordering};

let counter = AtomicU64::new(0);

// Atomic increment — no mutex needed
let prev = counter.fetch_add(1, Ordering::SeqCst);

// Compare-and-swap (CAS) loop
let mut old = counter.load(Ordering::Relaxed);
loop {
    let new = old + 1;
    match counter.compare_exchange_weak(old, new, Ordering::SeqCst, Ordering::Relaxed) {
        Ok(_) => break,
        Err(current) => old = current, // retry with the current value
    }
}
```

### Building a Lock-Free Counter

```rust
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

let counter = AtomicU64::new(0);
let mut handles = vec![];

for _ in 0..10 {
    handles.push(thread::spawn(|| {
        for _ in 0..10000 {
            counter.fetch_add(1, Ordering::Relaxed);
        }
    }));
}

for h in handles { h.join().unwrap(); }
println!("{}", counter.load(Ordering::Relaxed)); // 100000
```

### Acquire-Release Semantics

Release-Acquire forms a **happens-before** relationship. A store with `Release` synchronizes with a load with `Acquire` that reads the stored value. This guarantees that all writes before the `Release` store are visible to the thread doing the `Acquire` load.

```rust
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

let data = AtomicU64::new(0);
let ready = AtomicBool::new(false);

// Thread 1: Producer
data.store(42, Ordering::Relaxed);
ready.store(true, Ordering::Release); // everything above is visible now

// Thread 2: Consumer
if ready.load(Ordering::Acquire) { // synchronizes with Release
    assert_eq!(data.load(Ordering::Relaxed), 42); // guaranteed to see 42
}
```

### The ABA Problem

In lock-free data structures using CAS, a pointer can change from A → B → A. The CAS succeeds, but the memory pointed to by A may have been freed and reallocated. Solutions include tagged pointers or hazard pointers.

## Common Mistakes

1. **Using Relaxed when you need ordering** — Relaxed is fast but provides no synchronization. Without Acquire/Release, stores in one thread may never become visible to another.
2. **Overusing SeqCst** — It's the easiest to reason about but generates memory barrier instructions on many architectures. Prefer `Acquire`/`Release` for performance.
3. **Assuming SeqCst is free** — On x86, SeqCst loads/stores are not much more expensive than relaxed. On ARM, the cost is significant.
4. **Using atomics for large data** — Atomics work on single machine words. For larger data structures, use Mutex or RwLock.
5. **The ABA problem in lock-free structures** — When using CAS on pointers, always consider ABA.

## Atomic vs Mutex: When to Use Which

- **Mutex** — Simple, safe, works for any data size. Use by default.
- **Atomics** — Single counters, flags, or machine-word-sized state. Much faster under contention.
- **Lock-free data structures** — Queue, stack, or HashMap with atomics. Hard to get right but can eliminate contention.

## Related Modules

- **arc_mutex** — Shared-state concurrency with locks
- **threading** — OS threads and scoped threads
- **channels** — Lock-free channels built on atomics
- **memory_management** — Memory ordering and the memory model

## Learning Outcomes

- Understand memory ordering and the guarantees of each ordering level
- Use atomic types for lock-free counters, flags, and state machines
- Implement acquire-release semantics for safe data sharing
- Recognize common pitfalls like ABA and insufficient ordering
- Choose between atomics, Mutex, and lock-free structures

## Interview Questions

1. What is the difference between `Relaxed` and `SeqCst` ordering?
2. Explain the acquire-release pairing pattern. Why does it work?
3. What is a compare-and-swap (CAS) operation?
4. What is the ABA problem and how can you solve it?
5. When would you choose atomics over a Mutex?
6. What is a memory barrier and when does the compiler insert one?
7. How does `AtomicBool` differ from `Cell<bool>` in the context of threads?

## Keywords

`atomic`, `AtomicBool`, `AtomicU64`, `AtomicUsize`, `AtomicPtr`, `memory ordering`, `Ordering::Relaxed`, `Ordering::Acquire`, `Ordering::Release`, `Ordering::SeqCst`, `compare_exchange`, `CAS`, `fetch_add`, `lock-free`, `ABA problem`, `memory barrier`, `happens-before`, `synchronize-with`
