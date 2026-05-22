// ============================================================================
// Arc, Mutex, RwLock: Shared-State Concurrency in Rust
// ============================================================================
//
// Rust's ownership model prevents data races at compile time, but sometimes
// we NEED shared mutable state across threads. The standard library provides
// several tools for this, each with different trade-offs:
//
// ┌─────────────────────────────────────────────────────────────────────┐
// │                    Shared-State Concurrency Tools                    │
// ├───────────────┬──────────────┬──────────────┬───────────────────────┤
// │     Tool      │   Readers    │   Writers    │       Best For        │
// ├───────────────┼──────────────┼──────────────┼───────────────────────┤
// │ std::Mutex    │     1        │     1        │ Simple mutual excl.   │
// │ parking_lot   │     1        │     1        │ Faster mutex, no poi. │
// │ std::RwLock   │     N        │     1        │ Read-heavy workloads  │
// │ parking RwLock│     N        │     1        │ Faster RwLock         │
// │ DashMap       │     N        │     N        │ Concurrent HashMap    │
// └───────────────┴──────────────┴──────────────┴───────────────────────┘

use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Duration;

// ---------------------------------------------------------------------------
// 1. Arc<Mutex<T>>: The fundamental shared-mutable pattern
// ---------------------------------------------------------------------------
// Arc (Atomic Reference Counting) lets multiple threads OWN the same data.
// Mutex ensures only ONE thread accesses the data at a time.
//
//   Thread 1          Thread 2          Thread 3
//   ┌──────┐          ┌──────┐          ┌──────┐
//   │ .lock│          │ .lock│          │ .lock│
//   └──┬───┘          └──┬───┘          └──┬───┘
//      │                  │                  │
//      ▼                  ▼                  ▼
//   ┌───────────────────────────────────────────┐
//   │           Mutex (only one enters)          │
//   │  ┌─────────────────────────────────────┐  │
//   │  │         Shared Data (T)              │  │
//   │  └─────────────────────────────────────┘  │
//   └───────────────────────────────────────────┘
//      │                  │                  │
//      ▼                  ▼                  ▼
//   unlock              unlock              unlock

#[derive(Debug)]
struct SharedCounter {
    value: u32,
}

/// Demonstrates the basic Arc<Mutex<T>> pattern.
fn demo_arc_mutex_basic() {
    println!();
    println!("═══ Arc<Mutex<T>> Basic Pattern ═══");

    // Arc provides shared ownership across threads.
    // Mutex provides interior mutability (aka mutable access from shared ref).
    let counter = Arc::new(Mutex::new(SharedCounter { value: 0 }));

    let mut handles = Vec::new();

    // Spawn 10 threads, each incrementing the counter 1000 times.
    for i in 0..10 {
        let counter_clone = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            for _ in 0..1000 {
                // .lock() returns a MutexGuard (RAII guard).
                // The guard derefs to the inner T, giving us &mut T.
                // When the guard goes out of scope, the mutex is UNLOCKED.
                let mut guard = counter_clone.lock().unwrap();
                guard.value += 1;
            }
            // MutexGuard dropped here → lock released.
            // This is RAII (Resource Acquisition Is Initialization).
            println!("Thread {i} finished incrementing");
        });
        handles.push(handle);
    }

    // Wait for all threads.
    for handle in handles {
        handle.join().unwrap();
    }

    // Access the result.
    let final_guard = counter.lock().unwrap();
    println!(
        "Final counter value: {} (expected 10000)",
        final_guard.value
    );
    // Guard dropped here.
}

// ---------------------------------------------------------------------------
// 2. std::sync::Mutex vs parking_lot::Mutex - Comparison
// ---------------------------------------------------------------------------
//
// std::sync::Mutex:  Wraps the OS mutex (futex on Linux, SRW on Windows).
//                    + Portable, stable, well-understood
//                    - Can be poisoned on panic
//                    - Slightly slower in contended cases
//                    - Requires unwrap() or proper error handling
//
// parking_lot::Mutex: User-space mutex using atomic operations + park/unpark.
//                     + Faster (no syscall in uncontended case)
//                     + No poisoning
//                     + More ergonomic (no unwrap needed)
//                     + Const fn new (no wrapping in Arc::new on stable)
//                     - External dependency

fn demo_mutex_comparison() {
    println!();
    println!("═══ std::sync::Mutex vs parking_lot::Mutex ═══");

    // std::sync::Mutex: wrapped in Result, can be poisoned
    let std_mutex = Arc::new(Mutex::new(0u64));
    let pl_mutex = Arc::new(parking_lot::Mutex::new(0u64));

    let mut handles = Vec::new();

    // Park the std_mutex in Arc for the threads
    let std_clone = Arc::clone(&std_mutex);
    let pl_clone = Arc::clone(&pl_mutex);

    let h1 = thread::spawn(move || {
        // std::sync::Mutex - must handle Result (poisoning)
        let start = std::time::Instant::now();
        for _ in 0..100_000 {
            let mut guard = std_clone.lock().unwrap();
            *guard += 1;
        }
        println!("std::sync::Mutex: 100k ops in {:?}", start.elapsed());
    });
    handles.push(h1);

    let h2 = thread::spawn(move || {
        // parking_lot::Mutex - no unwrap needed, returns guard directly
        let start = std::time::Instant::now();
        for _ in 0..100_000 {
            let mut guard = pl_clone.lock();
            *guard += 1;
        }
        println!("parking_lot::Mutex: 100k ops in {:?}", start.elapsed());
    });
    handles.push(h2);

    for h in handles {
        h.join().unwrap();
    }

    println!("std  final: {}", *std_mutex.lock().unwrap());
    println!("parking final: {}", *pl_mutex.lock());

    println!();
    println!("parking_lot advantages:");
    println!("  - No poisoning (less error handling boilerplate)");
    println!("  - Slightly faster in uncontended cases");
    println!("  - const fn new()");
    println!("  - Guards are Send (can send across .await points)");
    println!("std::sync advantages:");
    println!("  - No external dependency");
    println!("  - Poisoning can be a feature (detect inconsistent state)");
}

// ---------------------------------------------------------------------------
// 3. RwLock: Read-Heavy Workloads (many readers, rare writers)
// ---------------------------------------------------------------------------
// RwLock allows either:
//   - Multiple readers simultaneously (shared access), OR
//   - One writer exclusively (exclusive access)
//
// This is ideal when you have data that is READ often but WRITTEN rarely
// (e.g., configuration, caches, routing tables).
//
//   ┌──────┐  ┌──────┐  ┌──────┐
//   │Reader│  │Reader│  │Reader│  ← All can read concurrently
//   └──┬───┘  └──┬───┘  └──┬───┘
//      │          │          │
//      ▼          ▼          ▼
//   ┌───────────────────────────┐
//   │        RwLock             │
//   │  ┌─────────────────────┐  │
//   │  │    Shared Data T     │  │
//   │  └─────────────────────┘  │
//   └───────────────────────────┘
//               │
//               ▼
//          ┌────────┐
//          │ Writer │  ← Only one writer, no concurrent readers
//          └────────┘

fn demo_rwlock_read_heavy() {
    println!();
    println!("═══ RwLock: Read-Heavy Workload ═══");

    let data = Arc::new(RwLock::new(vec![1, 2, 3, 4, 5]));
    let mut handles = Vec::new();

    // Spawn 5 reader threads
    for id in 0..5 {
        let reader_data = Arc::clone(&data);
        let handle = thread::spawn(move || {
            for i in 0..10 {
                // Multiple readers can hold the read lock simultaneously.
                let guard = reader_data.read().unwrap();
                println!("Reader {id} (iteration {i}): sum = {}", guard.iter().sum::<i32>());
                // Read guard is dropped here → read lock released.
                thread::sleep(Duration::from_millis(10));
            }
        });
        handles.push(handle);
    }

    // Spawn 1 writer thread (less frequent writes)
    let writer_data = Arc::clone(&data);
    let writer = thread::spawn(move || {
        for i in 0..3 {
            thread::sleep(Duration::from_millis(100));
            // Only one writer, no readers allowed during write.
            let mut guard = writer_data.write().unwrap();
            guard.push(i + 10);
            println!("Writer added {}", i + 10);
        }
    });
    handles.push(writer);

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final data: {:?}", *data.read().unwrap());
}

// ---------------------------------------------------------------------------
// 4. Poisoning in std::sync::Mutex
// ---------------------------------------------------------------------------
// When a thread panics while holding a Mutex, the mutex becomes POISONED.
// This is a safety feature: the data may be in an inconsistent state.
//
// Future calls to .lock() will return Err(PoisonError).
// You can recover with .into_inner() on the error, but use caution.

fn demo_poisoning() {
    println!();
    println!("═══ Mutex Poisoning ═══");
    println!("When a thread panics holding a Mutex, the Mutex becomes POISONED.");
    println!("This signals that protected data may be in an inconsistent state.");
    println!();

    let lock = Arc::new(Mutex::new(42u32));

    // Spawn a thread that panics while holding the lock.
    let lock_clone = Arc::clone(&lock);
    let panicked = thread::spawn(move || {
        let _guard = lock_clone.lock().unwrap();
        // Panic while holding the lock → data is now in an unknown state.
        panic!("Intentional panic while holding the mutex!");
    });

    // Ignore the panic result
    let _ = panicked.join();

    // Try to lock the poisoned mutex.
    let result = lock.lock();
    match result {
        Ok(guard) => println!("Data: {guard} (unexpected - mutex wasn't poisoned)"),
        Err(poisoned) => {
            println!("Mutex is POISONED! The data may be inconsistent.");
            // You can still access the data through the error, but AT YOUR OWN RISK.
            let guard = poisoned.into_inner();
            println!("Recovered data (use with caution): {guard}");
        }
    }

    println!();
    println!("Note: parking_lot::Mutex does NOT have poisoning.");
    println!("If you need to detect inconsistent state, std::sync is better.");
    println!("If you never want to deal with poisoning, use parking_lot.");
}

// ---------------------------------------------------------------------------
// 5. Lock Scoping and RAII
// ---------------------------------------------------------------------------
// MutexGuard (the RAII guard) implements Deref and DerefMut,
// and Drop. When the guard is dropped, the lock is released.
//
// CRITICAL: Keep lock scopes as SMALL as possible to avoid contention.

fn demo_lock_scoping() {
    println!();
    println!("═══ Lock Scoping and RAII ═══");

    let data = Mutex::new(vec![1u32, 2, 3]);

    // GOOD: Small lock scope - do minimal work inside the lock.
    {
        let mut guard = data.lock().unwrap();
        guard.push(4);
        // The lock is released when `guard` goes out of scope here.
    }

    // BAD: Holding the lock while doing heavy computation.
    {
        let mut guard = data.lock().unwrap();
        guard.push(5);
        // DON'T do this - holding lock while doing expensve work:
        // std::thread::sleep(Duration::from_secs(1));
    }

    // EVEN BETTER: Extract what you need, then release.
    let last = {
        let guard = data.lock().unwrap();
        guard.last().copied() // Just read the value...
    }; // ...and release immediately.

    println!("Last element: {last:?}");
    println!("Full data: {:?}", data.lock().unwrap());
    println!();
    println!("Key rule: Acquire lock → do MINIMAL work → release lock.");
    println!("Never hold a lock across I/O, network calls, or sleep.");
}

// ---------------------------------------------------------------------------
// 6. DashMap: Concurrent HashMap
// ---------------------------------------------------------------------------
// A regular `HashMap<K, V>` is not `Send` or `Sync`.
// Wrapping it in `Arc<Mutex<HashMap>>` works but limits concurrency
// to ONE operation at a time.
//
// DashMap uses sharding: It splits the map into N shards, each with its own
// lock. Operations on different keys can proceed in PARALLEL.
//
//   ┌─────────────────────────────────────────────┐
//   │ DashMap                                      │
//   │  ┌──────────┐  ┌──────────┐  ┌──────────┐   │
//   │  │ Shard 0  │  │ Shard 1  │  │ Shard N  │   │
//   │  │ ┌──────┐ │  │ ┌──────┐ │  │ ┌──────┐ │   │
//   │  │ │ Lock  │ │  │ │ Lock  │ │  │ │ Lock  │ │  │
//   │  │ │HashMap│ │  │ │HashMap│ │  │ │HashMap│ │  │
//   │  │ └──────┘ │  │ └──────┘ │  │ └──────┘ │ │   │
//   │  └──────────┘  └──────────┘  └──────────┘   │
//   └─────────────────────────────────────────────┘

fn demo_dashmap() {
    println!();
    println!("═══ DashMap: Concurrent HashMap ═══");

    use dashmap::DashMap;

    let map = Arc::new(DashMap::new());
    let mut handles = Vec::new();

    // Multiple threads can insert concurrently.
    for i in 0..10 {
        let map_clone = Arc::clone(&map);
        handles.push(thread::spawn(move || {
            map_clone.insert(i, format!("value_{i}"));
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("DashMap size: {}", map.len());
    for entry in map.iter() {
        println!("  Key {} → {}", entry.key(), entry.value());
    }

    println!();
    println!("DashMap vs Arc<Mutex<HashMap>>:");
    println!("  DashMap: shard-level locking (N locks) → higher throughput");
    println!("  Mutex<HashMap>: one global lock → simpler but slower under contention");
    println!("  DashMap: no need for Arc (it's already Sync internally)");
}

// ---------------------------------------------------------------------------
// 7. Lock Granularity: Fine vs Coarse
// ---------------------------------------------------------------------------
// Coarse-grained locking: ONE lock for all data.
//   + Simple, no deadlock risk if only one lock
//   - Poor concurrency (everything serialized)
//
// Fine-grained locking: MANY locks, each protecting a small piece of data.
//   + High concurrency (unrelated ops proceed in parallel)
//   - Complex, higher deadlock risk, more memory overhead
//
//   Coarse:              Fine:
//   ┌──────────────┐    ┌──────┬──────┬──────┐
//   │  One Lock    │    │ L0   │ L1   │ L2   │
//   │  ┌────────┐  │    │ ┌──┐ │ ┌──┐ │ ┌──┐ │
//   │  │All Data│  │    │ │D0│ │ │D1│ │ │D2│ │
//   │  └────────┘  │    │ └──┘ │ └──┘ │ └──┘ │
//   └──────────────┘    └──────┴──────┴──────┘

fn demo_lock_granularity() {
    println!();
    println!("═══ Lock Granularity ═══");

    // Coarse: one lock for everything.
    struct CoarseCache {
        inner: Mutex<CoarseData>,
    }
    struct CoarseData {
        users: Vec<String>,
        config: std::collections::HashMap<String, String>,
    }

    let coarse = CoarseCache {
        inner: Mutex::new(CoarseData {
            users: vec!["alice".into(), "bob".into()],
            config: std::collections::HashMap::new(),
        }),
    };

    // Even if we only need config, we lock ALL data (including users).
    {
        let mut guard = coarse.inner.lock().unwrap();
        guard.config.insert("theme".into(), "dark".into());
        // Also unnecessarily blocks concurrent user readers.
    }

    println!("Coarse: Simple but limits concurrency.");

    // Fine-grained: separate locks for separate concerns.
    struct FineCache {
        users: Mutex<Vec<String>>,
        config: Mutex<std::collections::HashMap<String, String>>,
    }

    let fine = Arc::new(FineCache {
        users: Mutex::new(vec!["alice".into(), "bob".into()]),
        config: Mutex::new(std::collections::HashMap::new()),
    });

    // We can read users AND write config SIMULTANEOUSLY (different locks).
    let fine_clone = Arc::clone(&fine);
    let reader = thread::spawn(move || {
        let users = fine_clone.users.lock().unwrap();
        println!("Users (fine): {users:?}");
    });

    let config_writer = thread::spawn(move || {
        let mut cfg = fine.config.lock().unwrap();
        cfg.insert("theme".into(), "dark".into());
    });

    reader.join().unwrap();
    config_writer.join().unwrap();

    println!("Fine: Greater concurrency, but need to guard against deadlocks.");
}

// ---------------------------------------------------------------------------
// 8. Deadlock Prevention Strategies
// ---------------------------------------------------------------------------
// A deadlock occurs when:
//   Thread 1 holds Lock A and waits for Lock B
//   Thread 2 holds Lock B and waits for Lock A
//
//   Thread 1                   Thread 2
//   ┌─────────────┐            ┌─────────────┐
//   │ Lock(A) ✓   │            │ Lock(B) ✓   │
//   │ Lock(B) ... │──WAITING──▶│ Lock(A) ... │
//   └─────────────┘            └─────────────┘
//   Both threads are stuck forever.

#[allow(dead_code)]
fn demo_deadlock_prevention() {
    println!();
    println!("═══ Deadlock Prevention ═══");

    // Strategy 1: Consistent lock ordering
    // ALWAYS acquire locks in the same order (e.g., alphabetical).
    // Must use Arc to share across threads.
    let lock_a = Arc::new(Mutex::new(1u32));
    let lock_b = Arc::new(Mutex::new(2u32));

    // Safe: always acquire A before B.
    let la = Arc::clone(&lock_a);
    let lb = Arc::clone(&lock_b);
    let handle1 = thread::spawn(move || {
        let _a = la.lock().unwrap();
        thread::sleep(Duration::from_millis(10));
        let _b = lb.lock().unwrap();
        println!("Thread 1: acquired A → B (safe order)");
    });

    let la = Arc::clone(&lock_a);
    let lb = Arc::clone(&lock_b);
    let handle2 = thread::spawn(move || {
        let _a = la.lock().unwrap();
        thread::sleep(Duration::from_millis(10));
        let _b = lb.lock().unwrap();
        println!("Thread 2: acquired A → B (safe order)");
    });

    handle1.join().unwrap();
    handle2.join().unwrap();

    println!();
    println!("Deadlock prevention strategies:");
    println!("  1. Lock ordering: always acquire locks in the same order");
    println!("  2. Lock timeout: try_lock with a timeout (parking_lot::Mutex)");
    println!("  3. Avoid nested locks when possible");
    println!("  4. Use lock-free data structures (atomics, DashMap)");
    println!("  5. Use a single global lock if possible (coarse but safe)");
    println!("  6. acquire locks in a try_lock loop with backoff");
    println!();
    println!("parking_lot::ReentrantMutex: allows same thread to re-acquire");
    println!("  (but this is often a code smell)");
}

// ---------------------------------------------------------------------------
// 9. Parking Lot's RwLock for read-heavy workloads
// ---------------------------------------------------------------------------
fn demo_parking_lot_rwlock() {
    println!();
    println!("═══ parking_lot::RwLock (Read-Optimized) ═══");

    use parking_lot::RwLock as PlRwLock;

    let data = Arc::new(PlRwLock::new(String::from("Hello, ")));
    let mut handles = Vec::new();

    // Spawn 4 readers.
    for id in 0..4 {
        let r = Arc::clone(&data);
        handles.push(thread::spawn(move || {
            // parking_lot::RwLock read() returns a guard directly (no unwrap).
            let guard = r.read();
            println!("Reader {id}: {}", guard.len());
            // Note: parking_lot guards are not Send by default
            // (use Arc, not stack references, for thread safety).
        }));
    }

    // 1 writer
    let w = Arc::clone(&data);
    handles.push(thread::spawn(move || {
        let mut guard = w.write();
        guard.push_str("World!");
        println!("Writer modified the data");
    }));

    for h in handles {
        h.join().unwrap();
    }

    println!("Final value: {}", *data.read());
}

// ============================================================================
// Main: Run all demonstrations
// ============================================================================
fn main() {
    println!("═══ Arc, Mutex, RwLock: Shared-State Concurrency ═══");
    println!("This module demonstrates ALL the major shared-state concurrency");
    println!("patterns available in Rust.");

    demo_arc_mutex_basic();
    demo_mutex_comparison();
    demo_rwlock_read_heavy();
    demo_poisoning();
    demo_lock_scoping();
    demo_dashmap();
    demo_lock_granularity();
    demo_deadlock_prevention();
    demo_parking_lot_rwlock();

    println!();
    println!("═══ Summary ═══");
    println!("✓ Arc provides shared ownership across threads");
    println!("✓ Mutex provides exclusive access (one thread at a time)");
    println!("✓ RwLock provides concurrent reads, exclusive writes");
    println!("✓ parking_lot is faster but std::sync has poisoning");
    println!("✓ DashMap shards locks for concurrent map access");
    println!("✓ Lock granularity: fine vs coarse trade-off");
    println!("✓ Deadlock prevention: lock ordering is key");
    println!("✓ RAII guards ensure locks are released in all cases");
}
