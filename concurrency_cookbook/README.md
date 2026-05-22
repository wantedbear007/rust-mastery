# Rust Concurrency Cookbook

> *"Concurrency is not parallelism. Concurrency is about dealing with lots of things at once. Parallelism is about doing lots of things at once."* — Rob Pike

A practical guide to writing correct and efficient concurrent Rust code. Covers threads, synchronization, lock-free techniques, and common patterns.

---

## Table of Contents

- [Thread Safety in Rust](#thread-safety-in-rust)
- [Send and Sync](#send-and-sync)
- [Shared State Patterns](#shared-state-patterns)
- [Mutex, RwLock, and Atomics](#mutex-rwlock-and-atomics)
- [Lock-Free Programming](#lock-free-programming)
- [Actor Model](#actor-model)
- [Producer-Consumer Patterns](#producer-consumer-patterns)
- [Work Stealing](#work-stealing)
- [Data Parallelism with Rayon](#data-parallelism-with-rayon)
- [Deadlock Prevention](#deadlock-prevention)

---

## Thread Safety in Rust

### The Core Problem

Data races occur when:
1. Two or more threads access the same memory location
2. At least one access is a write
3. The accesses are not synchronized

In C/C++, data races result in undefined behavior. In Rust, the type system prevents them at compile time.

```rust
fn safe_concurrent() {
    let data = vec![1, 2, 3];
    std::thread::scope(|s| {
        s.spawn(|| println!("{:?}", &data));
        s.spawn(|| println!("{:?}", &data));
    });
}
```

### Scoped Threads

```rust
use std::thread;

fn scoped_threads() {
    let numbers = vec![1, 2, 3, 4, 5];
    thread::scope(|s| {
        s.spawn(|| println!("Thread 1: {:?}", &numbers));
        s.spawn(|| println!("Thread 2: {:?}", &numbers));
    });
    println!("Back in main: {:?}", numbers);
}
```

### Owned Threads

```rust
use std::thread;

fn owned_threads() {
    let data = vec![1, 2, 3];
    let handle = thread::spawn(move || {
        println!("{:?}", data);
    });
    handle.join().unwrap();
}
```

---

## Send and Sync

### The Marker Traits

```rust
// Send: types that can be transferred across threads
// Sync: types that can be shared across threads (&T is Send)

// Auto-implemented for most types
// Rc<T>: NOT Send (reference counting is not atomic)
// Arc<T>: Send + Sync (atomic reference counting)
// Cell<T>: NOT Sync (no synchronization)
// Mutex<T>: Send + Sync (if T: Send)
// RefCell<T>: NOT Sync
```

### Manual Send/Sync Implementation

```rust
struct MySafeType(*mut i32);

// Safety: my type is only used with proper synchronization
unsafe impl Send for MySafeType {}
unsafe impl Sync for MySafeType {}

// Better: wrap in standard synchronization primitives
struct SafeWrapper {
    inner: std::sync::Mutex<*mut i32>,
}
```

### Checking Send/Sync at Compile Time

```rust
fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

fn main() {
    assert_send::<std::sync::Arc<i32>>();
    assert_sync::<std::sync::Arc<i32>>();
    // assert_send::<std::rc::Rc<i32>>(); // COMPILE ERROR
}
```

---

## Shared State Patterns

### Arc<Mutex<T>>

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn shared_counter() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..100 {
                let mut guard = c.lock().unwrap();
                *guard += 1;
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }
    println!("Final count: {}", *counter.lock().unwrap()); // 1000
}
```

### Arc<RwLock<T>>

```rust
use std::sync::{Arc, RwLock};
use std::thread;

fn shared_config() {
    let config = Arc::new(RwLock::new(0));
    let mut handles = vec![];

    for _ in 0..5 {
        let c = Arc::clone(&config);
        handles.push(thread::spawn(move || {
            let config = c.read().unwrap();
            println!("Read config: {}", *config);
        }));
    }

    let c = Arc::clone(&config);
    handles.push(thread::spawn(move || {
        let mut config = c.write().unwrap();
        *config += 1;
    }));

    for h in handles {
        h.join().unwrap();
    }
}
```

### Arc<AtomicT>

```rust
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;

fn atomic_flags() {
    let running = Arc::new(AtomicBool::new(true));
    let counter = Arc::new(AtomicU64::new(0));

    let r = Arc::clone(&running);
    let c = Arc::clone(&counter);
    let worker = thread::spawn(move || {
        while r.load(Ordering::Relaxed) {
            c.fetch_add(1, Ordering::Relaxed);
        }
    });

    thread::sleep(std::time::Duration::from_millis(10));
    running.store(false, Ordering::Relaxed);
    worker.join().unwrap();
    println!("Counted to: {}", counter.load(Ordering::Relaxed));
}
```

---

## Mutex, RwLock, and Atomics

### std::sync::Mutex vs parking_lot::Mutex

```rust
// std::sync::Mutex: part of std, poisoning, 3-5x slower
// parking_lot::Mutex: external, no poisoning, faster (1 byte vs 40 bytes)

use parking_lot::Mutex as FastMutex;

fn compare_mutexes() {
    let std_mutex = std::sync::Mutex::new(0);
    let fast_mutex = FastMutex::new(0);
    // std: let guard = mutex.lock().unwrap();
    // parking_lot: let guard = mutex.lock();
}
```

### RwLock Performance

```rust
use std::sync::RwLock;

fn rwlock_example() {
    let lock = RwLock::new(vec![1, 2, 3]);

    let readers: Vec<_> = (0..10).map(|_| {
        thread::spawn(|| {
            let data = lock.read().unwrap();
            println!("Read: {:?}", &*data);
        })
    }).collect();

    let writer = thread::spawn(|| {
        let mut data = lock.write().unwrap();
        data.push(4);
    });
}
```

### Choosing the Right Atomic

```rust
use std::sync::atomic::*;

let flag = AtomicBool::new(false);
let counter = AtomicU64::new(0);
let index = AtomicUsize::new(0);

// Ordering::Relaxed - atomic only, no ordering
// Ordering::Acquire - for loads (barrier after)
// Ordering::Release - for stores (barrier before)
// Ordering::AcqRel - acquire + release (RMW operations)
// Ordering::SeqCst - globally consistent (most expensive)
```

---

## Lock-Free Programming

### When to Use Lock-Free

Use lock-free when: contention is high, critical section is tiny, you need predictable latency.
Do NOT use lock-free when: data is complex, critical section is large, you can use existing primitives.

### Simple Lock-Free Counter

```rust
use std::sync::atomic::{AtomicU64, Ordering};

struct LockFreeCounter {
    value: AtomicU64,
}

impl LockFreeCounter {
    fn new() -> Self {
        LockFreeCounter { value: AtomicU64::new(0) }
    }
    fn increment(&self) -> u64 {
        self.value.fetch_add(1, Ordering::AcqRel)
    }
    fn get(&self) -> u64 {
        self.value.load(Ordering::Acquire)
    }
}
```

### Lock-Free Stack (Treiber Stack)

```rust
use std::sync::atomic::{AtomicPtr, Ordering};

struct Node<T> {
    value: T,
    next: *const Node<T>,
}

struct LockFreeStack<T> {
    head: AtomicPtr<Node<T>>,
}

impl<T> LockFreeStack<T> {
    fn new() -> Self {
        LockFreeStack { head: AtomicPtr::new(std::ptr::null_mut()) }
    }

    fn push(&self, value: T) {
        let node = Box::into_raw(Box::new(Node { value, next: std::ptr::null() }));
        loop {
            let head = self.head.load(Ordering::Acquire);
            unsafe { (*node).next = head; }
            if self.head.compare_exchange(head, node, Ordering::Release, Ordering::Relaxed).is_ok() {
                break;
            }
        }
    }

    fn pop(&self) -> Option<T> {
        loop {
            let head = self.head.load(Ordering::Acquire);
            if head.is_null() { return None; }
            let next = unsafe { (*head).next };
            if self.head.compare_exchange(head, next as *mut _, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
                let value = unsafe { Box::from_raw(head) };
                return Some(value.value);
            }
        }
    }
}
```

### Crossbeam for Lock-Free Structures

```toml
[dependencies]
crossbeam = "0.8"
```

```rust
use crossbeam::epoch::{self, Atomic, Owned};

struct LockFreeList<T> {
    head: Atomic<Node<T>>,
}

struct Node<T> {
    value: T,
    next: Atomic<Node<T>>,
}

impl<T> LockFreeList<T> {
    fn insert(&self, value: T) {
        let guard = epoch::pin();
        let new_node = Owned::new(Node { value, next: Atomic::null() });
        let head = self.head.load(Ordering::Acquire, &guard);
        new_node.next.store(head, Ordering::Release);
        match self.head.compare_exchange(head, new_node, Ordering::Release, Ordering::Relaxed, &guard) {
            Ok(_) => {}
            Err(e) => { drop(e.new); }
        }
    }
}
```

---

## Actor Model

### Basic Actor with Channels

```rust
use std::sync::mpsc;
use std::thread;

enum Message {
    Increment,
    GetValue(mpsc::Sender<i32>),
}

fn counter_actor(receiver: mpsc::Receiver<Message>) {
    let mut count = 0;
    for msg in receiver {
        match msg {
            Message::Increment => count += 1,
            Message::GetValue(sender) => { let _ = sender.send(count); }
        }
    }
}

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || counter_actor(rx));

    tx.send(Message::Increment).unwrap();
    let (rtx, rrx) = mpsc::channel();
    tx.send(Message::GetValue(rtx)).unwrap();
    println!("Count: {}", rrx.recv().unwrap()); // 1
}
```

---

## Producer-Consumer Patterns

### Multiple Producers, Single Consumer

```rust
use std::sync::mpsc;
use std::thread;

fn producer_consumer() {
    let (tx, rx) = mpsc::channel::<i32>();
    let mut handles = vec![];

    for id in 0..4 {
        let tx = tx.clone();
        handles.push(thread::spawn(move || {
            for i in 0..10 {
                tx.send(id * 100 + i).unwrap();
            }
        }));
    }

    drop(tx); // Close the channel

    let results: Vec<_> = rx.iter().collect();
    println!("Got {} items", results.len());

    for h in handles {
        h.join().unwrap();
    }
}
```

### Bounded Channel with Backpressure

```rust
use std::sync::mpsc;
use std::thread;

fn bounded_channel() {
    let (tx, rx) = mpsc::sync_channel::<i32>(10); // buffer of 10

    let producer = thread::spawn(move || {
        for i in 0..100 {
            tx.send(i).unwrap(); // blocks if buffer is full
        }
    });

    let consumer = thread::spawn(move || {
        for item in rx {
            thread::sleep(std::time::Duration::from_millis(10));
            println!("Processed: {item}");
        }
    });

    producer.join().unwrap();
    consumer.join().unwrap();
}
```

---

## Work Stealing

### Rayon Work Stealing

```rust
use rayon::prelude::*;

fn work_stealing_example() {
    let data: Vec<_> = (0..10_000).collect();

    // Data automatically distributed across thread pool
    // Idle threads steal work from busy threads
    let sum: i32 = data.par_iter()
        .map(|x| x * x)
        .sum();

    println!("Sum: {sum}");
}
```

### Custom Work Stealing with crossbeam-deque

```toml
[dependencies]
crossbeam-deque = "0.8"
```

```rust
use crossbeam_deque::{Stealer, Worker};

fn custom_work_stealing() {
    let worker = Worker::new_fifo();
    let stealer = worker.stealer();

    // Push work to local queue
    for i in 0..100 {
        worker.push(i);
    }

    // Steal from another worker
    if let Some(task) = stealer.steal().success() {
        println!("Stole task: {task}");
    }
}
```

---

## Data Parallelism with Rayon

### Basic Parallel Iteration

```rust
use rayon::prelude::*;

fn main() {
    let numbers: Vec<_> = (0..1_000_000).collect();

    // Sequential
    let sum: u64 = numbers.iter().sum();

    // Parallel (automatically divides work across threads)
    let par_sum: u64 = numbers.par_iter().sum();

    assert_eq!(sum, par_sum);

    // Parallel map-reduce
    let result: u64 = numbers.par_iter()
        .map(|x| x * 2)
        .filter(|x| x % 3 == 0)
        .sum();
}
```

### Custom Thread Pool

```rust
use rayon::ThreadPoolBuilder;

fn custom_pool() {
    let pool = ThreadPoolBuilder::new()
        .num_threads(4)
        .thread_name(|i| format!("worker-{i}"))
        .build()
        .unwrap();

    pool.install(|| {
        (0..1000).into_par_iter().for_each(|i| {
            println!("Processing {i} on thread {:?}", std::thread::current().name());
        });
    });
}
```

### Parallel Sorting

```rust
use rayon::prelude::*;

fn parallel_sort() {
    let mut data: Vec<i32> = (0..1_000_000).rev().collect();

    // Parallel sort (much faster on large datasets)
    data.par_sort_unstable();

    // Parallel sort by key
    data.par_sort_by_key(|x| x % 10);
}
```

---

## Deadlock Prevention

### The Deadlock Triangle

Deadlocks require four conditions:
1. Mutual exclusion
2. Hold and wait
3. No preemption
4. Circular wait

Eliminate any one condition to prevent deadlocks.

### Lock Ordering

```rust
use std::sync::{Arc, Mutex};

struct Account {
    balance: Mutex<f64>,
    id: u64,
}

// WRONG: inconsistent lock order -> deadlock
fn transfer_bad(from: &Account, to: &Account, amount: f64) {
    let from_balance = from.balance.lock().unwrap();
    let to_balance = to.balance.lock().unwrap(); // DANGER: different order elsewhere
    // ...
}

// RIGHT: always lock in the same order (by ID)
fn transfer_good(from: &Account, to: &Account, amount: f64) {
    let (first, second) = if from.id < to.id { (from, to) } else { (to, from) };
    let first_balance = first.balance.lock().unwrap();
    let second_balance = second.balance.lock().unwrap();
    // ...
}
```

### Deadlock Detection with parking_lot

```rust
use parking_lot::Mutex;

fn deadlock_detection() {
    let m1 = Mutex::new(0);
    let m2 = Mutex::new(0);

    // parking_lot detects deadlocks and panics
    // Enable with: RUSTFLAGS="--cfg parking_lot_deadlock_detection"

    let _g1 = m1.lock();
    let _g2 = m2.lock();
}
```

### Timeout-Based Locking

```rust
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn try_lock_with_timeout<T>(mutex: &Mutex<T>, timeout: Duration) -> Option<std::sync::MutexGuard<'_, T>> {
    let start = std::time::Instant::now();
    loop {
        if let Ok(guard) = mutex.try_lock() {
            return Some(guard);
        }
        if start.elapsed() >= timeout {
            return None;
        }
        std::thread::yield_now();
    }
}
```

### Avoiding Common Deadlock Patterns

```rust
// Pattern 1: Callback deadlock
struct CallbackHandler {
    callbacks: Mutex<Vec<Box<dyn Fn() + Send>>>,
}

impl CallbackHandler {
    fn notify(&self) {
        // WRONG: holding lock while calling callbacks
        let callbacks = self.callbacks.lock().unwrap();
        for cb in callbacks.iter() {
            cb(); // Might try to lock self again!
        }
    }
}

// RIGHT: collect callbacks, release lock, then call
impl CallbackHandler {
    fn notify_fixed(&self) {
        let callbacks = self.callbacks.lock().unwrap();
        let cbs: Vec<_> = callbacks.iter().collect();
        drop(callbacks); // Release lock
        for cb in cbs { cb(); }
    }
}
```

### Async Deadlock Prevention

```rust
use tokio::sync::Mutex;

// In async code, holding a std::sync::MutexGuard across .await
// can cause deadlocks (it blocks the thread)

async fn async_deadlock(data: &Mutex<Vec<i32>>) {
    let mut guard = data.lock().await;
    guard.push(42);
    // tokio::time::sleep(...).await; // OK: tokio Mutex
    // But be careful with lock scope
}
```

### Loom: Concurrency Testing

```toml
[dev-dependencies]
loom = "0.7"
```

```rust
use loom::sync::atomic::AtomicUsize;
use loom::sync::Arc;
use loom::thread;

#[test]
fn concurrent_counter() {
    loom::model(|| {
        let counter = Arc::new(AtomicUsize::new(0));

        let c1 = counter.clone();
        let t1 = thread::spawn(move || {
            c1.fetch_add(1, loom::sync::atomic::Ordering::SeqCst);
        });

        let c2 = counter.clone();
        let t2 = thread::spawn(move || {
            c2.fetch_add(1, loom::sync::atomic::Ordering::SeqCst);
        });

        t1.join().unwrap();
        t2.join().unwrap();

        assert_eq!(counter.load(loom::sync::atomic::Ordering::SeqCst), 2);
    });
}
```

---

## Quick Reference

| Pattern | Tool | Example |
|---------|------|---------|
| Shared mutable state | `Arc<Mutex<T>>` | `Arc::new(Mutex::new(value))` |
| Read-heavy sharing | `Arc<RwLock<T>>` | `lock.read().unwrap()` |
| Simple counter | `AtomicUsize` | `fetch_add(1, Relaxed)` |
| Data parallelism | `rayon` | `data.par_iter().map(f)` |
| Work stealing | `crossbeam-deque` | `Worker::new_fifo()` |
| Actor model | `std::sync::mpsc` | Loop receiving messages |
| Producer-consumer | `mpsc::sync_channel` | Bounded queue |
| Scoped threads | `thread::scope` | Borrow locals safely |
| Concurrency testing | `loom` | `loom::model(|| ...)` |
| Deadlock detection | `parking_lot` | Enable cfg flag |

---

*Concurrency in Rust is safer than in any other systems language. The type system catches data races at compile time, and the ecosystem provides powerful, well-tested primitives for every concurrency pattern. Write correct code first, optimize only when profiling shows a bottleneck.*
