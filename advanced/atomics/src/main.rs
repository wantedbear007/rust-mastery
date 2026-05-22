// ============================================================================
// Rust Atomics: Atomic Types, Orderings, and Memory Models
// ============================================================================
//
// Atomics provide LOCK-FREE, THREAD-SAFE operations on primitive types.
// They are the foundation for all concurrency primitives (Mutex, Channels, Arc).
//
// ┌─────────────────────────────────────────────────────────────────────┐
// │                    Atomic Types Available                           │
// ├──────────────┬──────────┬──────────────────────────────────────────┤
// │    Type      │  Width   │           Platform Support               │
// ├──────────────┼──────────┼──────────────────────────────────────────┤
// │ AtomicBool   │   8 bits │ All                                      │
// │ AtomicI8/U8  │   8 bits │ All                                      │
// │ AtomicI16/U16│  16 bits │ All                                      │
// │ AtomicI32/U32│  32 bits │ All                                      │
// │ AtomicI64/U64│  64 bits │ Most (x86_64, aarch64)                   │
// │ AtomicPtr<T> │  ptr bits│ All                                      │
// │ AtomicUsize  │ ptr bits │ All                                      │
// └──────────────┴──────────┴──────────────────────────────────────────┘
//
// ┌─────────────────────────────────────────────────────────────────────┐
// │                       Memory Orderings                              │
// ├──────────────┬──────────┬──────────────────────────────────────────┤
// │  Ordering    │  Store   │  Load    │         Guarantee             │
// ├──────────────┼──────────┼──────────┼───────────────────────────────┤
// │ Relaxed      │    ✓     │    ✓     │ Atomic only, no ordering      │
// │ Release      │    ✓     │    ✗     │ Writes before release visible │
// │ Acquire      │    ✗     │    ✓     │ Reads after acquire see writes│
// │ AcqRel       │    ✓     │    ✓     │ Both acquire & release        │
// │ SeqCst       │    ✓     │    ✓     │ Single total order            │
// └──────────────┴──────────┴──────────┴───────────────────────────────┘

use std::sync::Arc;
use std::sync::atomic::*;
use std::thread;
use std::time::Duration;

// ═══════════════════════════════════════════════════════════════════════════
// SECTION 1: Basic Atomic Operations
// ═══════════════════════════════════════════════════════════════════════════

/// Demonstrates core atomic operations on different types.
fn demo_basic_atomics() {
    println!();
    println!("═══ Basic Atomic Operations ═══");

    // --- AtomicBool ---
    let flag = AtomicBool::new(false);
    // Store a value
    flag.store(true, Ordering::Relaxed);
    // Load a value
    let val = flag.load(Ordering::Relaxed);
    println!("AtomicBool: initial false → store(true) → load = {val}");

    // Swap (atomic exchange)
    let old = flag.swap(false, Ordering::Relaxed);
    println!("AtomicBool swap: swap(false) returned {old}, now = {}", flag.load(Ordering::Relaxed));

    // --- AtomicUsize ---
    let counter = AtomicUsize::new(0);
    counter.store(42, Ordering::Relaxed);
    println!("AtomicUsize: store(42) → load = {}", counter.load(Ordering::Relaxed));

    // --- AtomicI32 ---
    let signed = AtomicI32::new(-10);
    signed.store(100, Ordering::Relaxed);
    println!("AtomicI32: store(100) → load = {}", signed.load(Ordering::Relaxed));
}

// ═══════════════════════════════════════════════════════════════════════════
// SECTION 2: fetch_add / fetch_sub / fetch_and / fetch_or / fetch_xor
// ═══════════════════════════════════════════════════════════════════════════

/// Demonstrates read-modify-write (RMW) operations.
fn demo_fetch_ops() {
    println!();
    println!("═══ fetch_* Operations (RMW) ═══");
    println!("These atomically read, modify, AND write back.");

    let x = AtomicI32::new(10);

    // fetch_add: returns the OLD value, sets new = old + val
    let old = x.fetch_add(5, Ordering::Relaxed);
    println!("fetch_add(5): old={old}, new={}", x.load(Ordering::Relaxed));

    // fetch_sub
    let old = x.fetch_sub(3, Ordering::Relaxed);
    println!("fetch_sub(3): old={old}, new={}", x.load(Ordering::Relaxed));

    // fetch_and (bitwise AND)
    x.store(0b1100, Ordering::Relaxed);
    let old = x.fetch_and(0b1010, Ordering::Relaxed);
    println!("fetch_and(0b1010): old={old:b}, new={:b}", x.load(Ordering::Relaxed));

    // fetch_or (bitwise OR)
    x.store(0b1100, Ordering::Relaxed);
    let old = x.fetch_or(0b0011, Ordering::Relaxed);
    println!("fetch_or(0b0011): old={old:b}, new={:b}", x.load(Ordering::Relaxed));

    // fetch_xor (bitwise XOR)
    x.store(0b1111, Ordering::Relaxed);
    let old = x.fetch_xor(0b0101, Ordering::Relaxed);
    println!("fetch_xor(0b0101): old={old:b}, new={:b}", x.load(Ordering::Relaxed));
}

// ═══════════════════════════════════════════════════════════════════════════
// SECTION 3: compare_exchange and compare_exchange_weak
// ═══════════════════════════════════════════════════════════════════════════

/// compare_exchange is the most powerful atomic operation (CAS).
/// It atomically compares the current value to `current`, and if equal,
/// stores `new`. Otherwise, it loads the actual value into `current`.
///
/// Returns Ok(old_value) if the exchange happened, or Err(actual_value) if not.
fn demo_compare_exchange() {
    println!();
    println!("═══ compare_exchange & CAS ═══");

    let atomic = AtomicI32::new(10);

    // Successful CAS: current == 10, so we store 20.
    let result = atomic.compare_exchange(10, 20, Ordering::SeqCst, Ordering::Relaxed);
    match result {
        Ok(old) => println!("CAS success: old={old}, new={}", atomic.load(Ordering::Relaxed)),
        Err(actual) => println!("CAS failed: expected 10, actual {actual}"),
    }

    // Failed CAS: current is now 20, not 10, so no write happens.
    let result = atomic.compare_exchange(10, 30, Ordering::SeqCst, Ordering::Relaxed);
    match result {
        Ok(old) => println!("CAS success: old={old}"),
        Err(actual) => println!("CAS failed: expected 10, actual {actual} (no write)"),
    }

    // compare_exchange_weak: like compare_exchange but may spuriously fail
    // on some platforms (ARM). Use in a loop (CAS loop).
    // Weak is faster on ARM because it doesn't need a load-reserve/store-conditional pair.
    println!();
    println!("compare_exchange_weak is identical but may spuriously fail.");
    println!("Use compare_exchange_weak in a loop for ARM performance.");
    println!("Use compare_exchange (strong) when you don't want to loop.");
}

// ═══════════════════════════════════════════════════════════════════════════
// SECTION 4: CAS Loop (Lock-Free Increment)
// ═══════════════════════════════════════════════════════════════════════════

/// A lock-free counter using a CAS loop.
/// This is how all atomic increment is actually implemented on some platforms.
fn demo_cas_loop() {
    println!();
    println!("═══ CAS Loop (Lock-Free Counter) ═══");

    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = Vec::new();

    for _ in 0..8 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                // Classic CAS loop (lock-free increment):
                loop {
                    let current = c.load(Ordering::Relaxed);
                    // If the value hasn't changed since we loaded it, store new.
                    // If it HAS changed, retry.
                    if c
                        .compare_exchange_weak(current, current + 1, Ordering::Relaxed, Ordering::Relaxed)
                        .is_ok()
                    {
                        break; // Successfully incremented.
                    }
                    // CAS failed → someone else changed it → retry.
                    // This is NOT a spinlock - it's lock-free (no thread blocks).
                }
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!(
        "CAS loop counter: {} (expected 8000)",
        counter.load(Ordering::Relaxed)
    );
    println!("Note: fetch_add is a single RMW instruction on most platforms.");
    println!("The CAS loop is shown for educational purposes - use fetch_add directly.");
}

// ═══════════════════════════════════════════════════════════════════════════
// SECTION 5: Memory Ordering Diagrams
// ═══════════════════════════════════════════════════════════════════════════

/// Explains what each memory ordering actually guarantees.
fn demo_memory_orderings() {
    println!();
    println!("═══ Memory Ordering Guarantees ═══");

    println!();
    println!("Relaxed:");
    println!("  ┌──────┐     ┌──────┐");
    println!("  │ Thread 1 │     │ Thread 2 │");
    println!("  │ x.store(1)│     │ y.store(1)│");
    println!("  │ y.store(1)│     │ x.store(1)│");
    println!("  └──────────┘     └──────────┘");
    println!("  Both threads can see operations in DIFFERENT orders.");
    println!("  Thread 1 may see: x=1, y=1");
    println!("  Thread 2 may see: y=1, x=1");
    println!("  No guarantees at ALL beyond atomicity.");

    println!();
    println!("Release / Acquire:");
    println!("  ┌───────────────────┐     ┌────────────────────┐");
    println!("  │ Thread 1 (Producer) │     │ Thread 2 (Consumer) │");
    println!("  │ data = 42           │     │ while !ready.load()│");
    println!("  │ ready.store(true, R)│     │   spin wait loop  │");
    println!("  └─────────┬─────────┘     │ println!(data)     │");
    println!("            │                └────────────────────┘");
    println!("            │ Release ensures that writes BEFORE the store");
    println!("            │ are visible to the thread that ACQUIREs.");
    println!("  Release ──┼──→ Acquire");
    println!("  \"happens-before\" relationship established.");

    println!();
    println!("SeqCst (Sequential Consistency):");
    println!("  All SeqCst operations form a SINGLE total order.");
    println!("  Every thread sees the SAME sequence of events.");
    println!("  ┌──────┐   ┌──────┐   ┌──────┐");
    println!("  │ T1:  │   │ T2:  │   │ T3:  │");
    println!("  │ x=1  │   │ y=1  │   │ see: │");
    println!("  │      │   │      │   │ x=1  │");
    println!("  │      │   │      │   │ y=1  │ ← ALL threads agree");
    println!("  └──────┘   └──────┘   └──────┘");
    println!("  Most intuitive, but most expensive (memory barrier).");
    println!("  On x86, SeqCst stores are more expensive than Release.");
}

// ═══════════════════════════════════════════════════════════════════════════
// SECTION 6: Real-World Examples
// ═══════════════════════════════════════════════════════════════════════════

/// 1. Atomic Flag (simple shutdown signal)
fn demo_atomic_flag() {
    println!();
    println!("═══ Atomic Flag: Graceful Shutdown ═══");

    let shutdown = Arc::new(AtomicBool::new(false));
    let s = Arc::clone(&shutdown);

    let worker = thread::spawn(move || {
        while !s.load(Ordering::Acquire) {
            println!("  Worker is running...");
            thread::sleep(Duration::from_millis(30));
        }
        println!("  Worker saw shutdown flag, exiting.");
    });

    thread::sleep(Duration::from_millis(100));
    shutdown.store(true, Ordering::Release);
    println!("  Main: set shutdown flag.");
    worker.join().unwrap();
    println!("  Worker joined successfully.");
}

/// 2. Atomic Counter (shared statistics)
fn demo_atomic_counter() {
    println!();
    println!("═══ Atomic Counter: Shared Statistics ═══");

    let requests_served = Arc::new(AtomicUsize::new(0));
    let bytes_sent = Arc::new(AtomicU64::new(0));
    let mut handles = Vec::new();

    for id in 0..5 {
        let r = Arc::clone(&requests_served);
        let b = Arc::clone(&bytes_sent);
        handles.push(thread::spawn(move || {
            for _ in 0..100 {
                // Simulate serving a request of varying size.
                let size = 64 + (id * 10);
                r.fetch_add(1, Ordering::Relaxed);
                b.fetch_add(size, Ordering::Relaxed);
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("  Requests served: {}", requests_served.load(Ordering::Relaxed));
    println!("  Total bytes sent: {}", bytes_sent.load(Ordering::Relaxed));
}

/// 3. Atomic ID Generator (monotonically increasing IDs)
fn demo_atomic_id_generator() {
    println!();
    println!("═══ Atomic ID Generator ═══");

    let next_id = Arc::new(AtomicU64::new(1));
    let mut handles = Vec::new();

    for _ in 0u64..10 {
        let id_gen = Arc::clone(&next_id);
        handles.push(thread::spawn(move || {
            // fetch_add returns the OLD value, so we get unique IDs.
            // Even if two threads call this simultaneously, they get different IDs.
            let my_id = id_gen.fetch_add(1, Ordering::Relaxed);
            println!("  Thread got ID: {my_id}");
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("  Next available ID: {}", next_id.load(Ordering::Relaxed));
    println!("  All IDs are unique, no locks needed.");
}

// ═══════════════════════════════════════════════════════════════════════════
// SECTION 7: Sequential Consistency vs Performance
// ═══════════════════════════════════════════════════════════════════════════

/// Demonstrates the performance difference between orderings.
fn demo_seqcst_vs_relaxed() {
    println!();
    println!("═══ SeqCst vs Relaxed Performance ═══");

    let relaxed = AtomicU64::new(0);
    let seqcst = AtomicU64::new(0);

    // This isn't a perfect benchmark, but it shows the overhead difference.
    const ITERATIONS: u64 = 10_000_000;

    let start = std::time::Instant::now();
    for _ in 0..ITERATIONS {
        relaxed.store(1, Ordering::Relaxed);
        relaxed.load(Ordering::Relaxed);
    }
    let relaxed_time = start.elapsed();

    let start = std::time::Instant::now();
    for _ in 0..ITERATIONS {
        seqcst.store(1, Ordering::SeqCst);
        seqcst.load(Ordering::SeqCst);
    }
    let seqcst_time = start.elapsed();

    println!("Relaxed: {relaxed_time:?} for {ITERATIONS} ops");
    println!("SeqCst:  {seqcst_time:?} for {ITERATIONS} ops");

    if seqcst_time > relaxed_time {
        let ratio = seqcst_time.as_nanos() as f64 / relaxed_time.as_nanos() as f64;
        println!("SeqCst is {ratio:.2}x slower");
    }
    println!();
    println!("On x86, the difference is small for loads (all are Acquire-like).");
    println!("On ARM, the difference is larger because ARM has a weaker memory model.");
    println!("Rule: Use the WEAKEST ordering that guarantees correctness.");
}

// ═══════════════════════════════════════════════════════════════════════════
// SECTION 8: Atomics vs Mutex - When to Use Each
// ═══════════════════════════════════════════════════════════════════════════

fn demo_atomics_vs_mutex() {
    println!();
    println!("═══ Atomics vs Mutex ═══");
    println!();
    println!("Use ATOMICS when:");
    println!("  ✓ Simple integer/boolean state (counters, flags, IDs)");
    println!("  ✓ You need lock-free progress guarantees");
    println!("  ✓ Performance is critical (low contention)");
    println!("  ✓ In interrupt handlers or signal handlers (can't block)");
    println!();
    println!("Use MUTEX when:");
    println!("  ✓ You need to protect complex data (structs, strings, collections)");
    println!("  ✓ You need to synchronize MULTIPLE fields atomically");
    println!("  ✓ The critical section is large (many operations)");
    println!("  ✓ You need condition variables (Mutex + Condvar)");
    println!();
    println!("Key insight:");
    println!("  A Mutex is built FROM an atomic (a spinlock or futex).");
    println!("  Atomics are the foundation; Mutex is a higher-level abstraction.");
    println!("  Choose the right TOOL for the complexity of your data.");
}

// ═══════════════════════════════════════════════════════════════════════════
// MAIN
// ═══════════════════════════════════════════════════════════════════════════

fn main() {
    println!("═══ Rust Atomics: Atomic Types, Orderings, and Memory Model ═══");
    println!("This module demonstrates all atomic types, all orderings,");
    println!("CAS operations, lock-free patterns, and memory ordering guarantees.");
    println!();

    demo_basic_atomics();
    demo_fetch_ops();
    demo_compare_exchange();
    demo_cas_loop();
    demo_memory_orderings();
    demo_atomic_flag();
    demo_atomic_counter();
    demo_atomic_id_generator();
    demo_seqcst_vs_relaxed();
    demo_atomics_vs_mutex();

    println!();
    println!("═══ Summary ═══");
    println!("✓ AtomicBool, AtomicUsize, AtomicI32, AtomicI64");
    println!("✓ fetch_add/sub/and/or/xor for RMW operations");
    println!("✓ compare_exchange for CAS (strong) and CAS loop (weak)");
    println!("✓ Relaxed: no ordering guarantees (fastest)");
    println!("✓ Release/Acquire: happens-before relationship");
    println!("✓ SeqCst: total global order (safest, most expensive)");
    println!("✓ Real patterns: flags, counters, ID generators");
    println!("✓ Atomics for simple state, Mutex for complex state");
}
