// ============================================================================
// Rust Threading: std::thread, Scoped Threads, Send, Sync, TLS
// ============================================================================
//
// Threads are the OS-level unit of execution. Rust provides safe abstractions
// over OS threads with std::thread. Each thread has its own stack and runs
// concurrently with others.
//
// ┌─────────────────────────────────────────────────────────────────────┐
// │                      Threading Concepts                             │
// ├─────────────────────────────────────────────────────────────────────┤
// │                                                                     │
// │  Process                                                            │
// │  ┌──────────────────────────────────────────────────────┐          │
// │  │  Thread 1 (main)    Thread 2          Thread 3       │          │
// │  │  ┌──────────────┐  ┌──────────────┐  ┌────────────┐ │          │
// │  │  │ Stack: 2MB   │  │ Stack: 2MB   │  │ Stack: 2MB │ │          │
// │  │  │ Registers    │  │ Registers    │  │ Registers  │ │          │
// │  │  └──────────────┘  └──────────────┘  └────────────┘ │          │
// │  │  ┌──────────────────────────────────────────────────┘          │
// │  │  │  Shared: Heap, File Descriptors, Code                      │
// │  │  └─────────────────────────────────────────────────────────────│
// │  └────────────────────────────────────────────────────────────────┘
//
// Key terms:
//   Send:  A type that can be transferred across thread boundaries.
//   Sync:  A type that can be shared across threads (&T is Send).

use std::thread;
use std::time::Duration;

// ═══════════════════════════════════════════════════════════════════════════
// 1. std::thread::spawn with Closures
// ═══════════════════════════════════════════════════════════════════════════
// The most basic way to create a thread: spawn a closure.

fn demo_spawn_basic() {
    println!();
    println!("═══ thread::spawn Basic ═══");
    println!("thread::spawn takes a closure and runs it on a new thread.");

    // Spawn a thread that does some work.
    let handle = thread::spawn(|| {
        for i in 1..=5 {
            println!("  Child thread: iteration {i}");
            thread::sleep(Duration::from_millis(10));
        }
    });

    // Main thread continues concurrently.
    for i in 1..=3 {
        println!("  Main thread: iteration {i}");
        thread::sleep(Duration::from_millis(10));
    }

    // Wait for the child thread to finish.
    handle.join().unwrap();
    println!("  Child thread joined.");
}

// ═══════════════════════════════════════════════════════════════════════════
// 2. JoinHandle and Joining
// ═══════════════════════════════════════════════════════════════════════════
// thread::spawn returns a JoinHandle. Calling .join() blocks until the
// thread completes and returns the result.

fn demo_join_handle() {
    println!();
    println!("═══ JoinHandle ═══");
    println!("JoinHandle::join() waits for thread completion and returns Result.");

    // Threads can return values.
    let handle = thread::spawn(|| {
        // Do some computation
        thread::sleep(Duration::from_millis(20));
        42 // Return value from the thread
    });

    // join() blocks until the thread finishes and gives us the result.
    match handle.join() {
        Ok(result) => println!("  Thread returned: {result}"),
        Err(_panic_info) => println!("  Thread panicked!"),
    }

    // Thread that panics.
    let handle = thread::spawn(|| {
        panic!("Intentional panic!");
    });

    match handle.join() {
        Ok(_) => println!("  Unexpected: thread didn't panic"),
        Err(_) => println!("  Thread panicked (expected) - caught by join()"),
    }

    println!("  join() is how you propagate errors from threads.");
    println!("  Without join(), the thread is detached on handle drop.");
}

// ═══════════════════════════════════════════════════════════════════════════
// 3. Move Semantics in Threads
// ═══════════════════════════════════════════════════════════════════════════
// Closures in threads must own their data because the thread may outlive
// the closure's scope. Use `move` to transfer ownership.

fn demo_move_semantics() {
    println!();
    println!("═══ Move Semantics in Threads ═══");
    println!("Thread closures must use `move` to own captured data.");

    let data = vec![1, 2, 3, 4, 5];
    println!("  Main: data = {data:?}");

    // Without `move`: won't compile because the thread may outlive `data`.
    // let handle = thread::spawn(|| {
    //     println!("Child: data = {data:?}"); // ERROR: `data` may not live long enough
    // });

    // With `move`: ownership of `data` is transferred to the thread.
    let handle = thread::spawn(move || {
        println!("  Child: data = {data:?}");
        // `data` is dropped here when the thread finishes.
    });

    // Can't use `data` here anymore - ownership was moved.
    // println!("Main: {data:?}"); // ERROR: use of moved value

    handle.join().unwrap();
    println!("  After join: data was moved to the thread.");

    println!();
    println!("  The `move` keyword transfers ownership to the closure.");
    println!("  This is REQUIRED for spawned threads (lifetime safety).");
}

// ═══════════════════════════════════════════════════════════════════════════
// 4. std::thread::scope (Scoped Threads)
// ═══════════════════════════════════════════════════════════════════════════
// Scoped threads allow borrowing data WITHOUT move, because the scope
// guarantees all threads finish before the scope ends.

fn demo_scoped_threads() {
    println!();
    println!("═══ Scoped Threads (std::thread::scope) ═══");
    println!("Scoped threads can BORROW data - no `move` needed.");
    println!("All threads MUST finish before the scope exits.");

    let names = vec!["Alice", "Bob", "Charlie"];
    let mut results = Vec::new();

    // thread::scope creates a scope where spawned threads are guaranteed
    // to finish before the scope ends.
    thread::scope(|s| {
        // We can borrow `names` because the scope ensures all threads
        // finish before `names` is dropped.
        for name in &names {
            s.spawn(move || {
                println!("  Scoped thread: Hello, {name}!");
                thread::sleep(Duration::from_millis(10));
            });
        }

        // We can also mutate data from scoped threads.
        s.spawn(|| {
            results.push("From scoped thread".to_string());
        });
    });
    // All threads have finished at this point.

    println!("  After scope: results = {results:?}");
    println!("  (without scope, we'd need Arc<Mutex<Vec<String>>>)");

    println!();
    println!("  Scoped threads advantages:");
    println!("    ✓ Borrow data (no move, no Arc)");
    println!("    ✓ Safe mutation without Mutex");
    println!("    ✓ All threads complete before scope ends");
    println!("    ✓ Great for fork-join parallelism");
}

// ═══════════════════════════════════════════════════════════════════════════
// 5. Thread Builder (Name, Stack Size)
// ═══════════════════════════════════════════════════════════════════════════
// Thread::Builder provides fine-grained control over thread creation.

fn demo_thread_builder() {
    println!();
    println!("═══ Thread Builder ═══");
    println!("Thread::Builder lets you set name, stack size, and priority.");

    let builder = thread::Builder::new()
        .name("worker-thread-1".into())
        .stack_size(64 * 1024); // 64KB stack (default is 2MB)

    let handle = builder
        .spawn(|| {
            // Get the current thread's name.
            let name = thread::current().name().unwrap_or("<unnamed>").to_string();
            println!("  Thread name: {name}");

            // Check stack size (can't read it directly, but builder set it).
            println!("  Thread ID: {:?}", thread::current().id());
        })
        .unwrap();

    handle.join().unwrap();

    println!();
    println!("  Use Thread::Builder when you need:");
    println!("    ✓ Named threads (helpful for debugging)");
    println!("    ✓ Custom stack sizes (embedded, constrained environments)");
    println!("    ✓ Thread priority (platform-specific)");
}

// ═══════════════════════════════════════════════════════════════════════════
// 6. Thread Sleep and yield_now
// ═══════════════════════════════════════════════════════════════════════════

fn demo_sleep_yield() {
    println!();
    println!("═══ Sleep and yield_now ═══");

    // thread::sleep: blocks the CURRENT THREAD for a duration.
    // The thread is taken off the CPU scheduler queue.
    let start = std::time::Instant::now();
    thread::sleep(Duration::from_millis(50));
    println!("  thread::sleep(50ms) took {:?}", start.elapsed());

    // thread::yield_now: cooperatively yields the CPU to another thread.
    // The thread is moved to the back of the scheduler queue.
    println!("  thread::yield_now() hints the scheduler to run another thread.");

    // Compare: busy wait vs sleep vs yield.
    println!();
    println!("  Comparison:");
    println!("    sleep:    Thread is de-scheduled for N time (no CPU usage)");
    println!("    yield_now: Thread yields but may be rescheduled immediately");
    println!("    busy loop: Thread hogs CPU (spin wait)");
    println!();
    println!("  Use sleep() for waiting (I/O, timers).");
    println!("  Use yield_now() sparingly (spin-lock backoff).");
    println!("  NEVER use busy loops in production code.");
}

// ═══════════════════════════════════════════════════════════════════════════
// 7. Send and Sync Traits
// ═══════════════════════════════════════════════════════════════════════════
//
// Send:  A type T is Send if it's safe to TRANSFER ownership to another thread.
// Sync:  A type T is Sync if it's safe to SHARE a reference &T across threads.
//
//   trait Send:   &T is NOT necessarily Send (e.g., Rc<T> is not Send)
//   trait Sync:   &T is Send  (T is Sync means references can be shared)
//
//   Most types are auto-Send and auto-Sync. Notable exceptions:
//   - Rc<T>: not Send (non-atomic reference counting)
//   - RefCell<T>: not Sync (no thread safety)
//   - *const T, *mut T: neither Send nor Sync (raw pointers)

fn demo_send_sync() {
    println!();
    println!("═══ Send and Sync Traits ═══");

    println!("  Send:  Can TRANSFER ownership to another thread.");
    println!("  Sync:  Can SHARE a reference (&T) across threads.");
    println!();
    println!("  Auto-implemented for most types.");
    println!();
    println!("  Send examples:");
    println!("    ✓ i32, String, Vec<T>, Box<T> are Send");
    println!("    ✗ Rc<T> is NOT Send (uses non-atomic reference counting)");
    println!("    ✗ *const T, *mut T are NOT Send (raw pointers)");
    println!();
    println!("  Sync examples:");
    println!("    ✓ i32, String, Mutex<T>, Arc<T> are Sync");
    println!("    ✗ RefCell<T> is NOT Sync (no thread safety on borrow)");
    println!("    ✗ Cell<T> is NOT Sync (no thread safety)");
    println!();
    println!("  Arc<T>: Send + Sync when T: Send + Sync");
    println!("  Mutex<T>: Send + Sync when T: Send");
    println!("  RwLock<T>: Send + Sync when T: Send + Sync");

    // Demonstrate that Rc is not Send.
    use std::rc::Rc;
    let _rc = Rc::new(5);
    // thread::spawn(move || { println!("{}", _rc); });
    // ERROR: Rc<i32> cannot be sent between threads safely
    println!();
    println!("  Rc<T> is not Send - the compiler prevents data races.");
    println!("  Use Arc<T> for shared ownership across threads.");
}

// ═══════════════════════════════════════════════════════════════════════════
// 8. Thread-Local Storage (thread_local!)
// ═══════════════════════════════════════════════════════════════════════════
// Each thread gets its OWN copy of the variable. No synchronization needed.

thread_local! {
    /// Each thread has its own counter. Started at 0 per thread.
    static THREAD_COUNTER: std::cell::Cell<u32> = std::cell::Cell::new(0);
}

fn demo_thread_local_storage() {
    println!();
    println!("═══ Thread-Local Storage ═══");
    println!("thread_local! creates a variable with a PER-THREAD copy.");
    println!("No synchronization needed - each thread has its own.");

    // On the main thread, access the TLS.
    THREAD_COUNTER.with(|c| {
        c.set(c.get() + 10);
        println!("  Main thread TLS: {}", c.get());
    });

    // Spawn threads, each with their own TLS.
    let mut handles = Vec::new();
    for id in 0..3 {
        handles.push(thread::spawn(move || {
            THREAD_COUNTER.with(|c| {
                let old = c.get();
                c.set(id + 1);
                println!("  Thread {id} TLS: {old} → {new}", new = c.get());
            });
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    // Main thread's TLS is untouched.
    THREAD_COUNTER.with(|c| {
        println!("  Main thread TLS (after children): {} (unchanged)", c.get());
    });

    println!();
    println!("  Use TLS for:");
    println!("    ✓ Per-thread caches (e.g., memory allocator)");
    println!("    ✓ Random number generator state");
    println!("    ✓ Logging context (request IDs in web servers)");
    println!("    ✓ Any per-thread data that doesn't need sharing");
}

// ═══════════════════════════════════════════════════════════════════════════
// MAIN
// ═══════════════════════════════════════════════════════════════════════════

fn main() {
    println!("═══ Rust Threading ═══");
    println!("This module demonstrates std::thread, scoped threads, Send/Sync,");
    println!("thread builders, sleep/yield, and thread-local storage.");
    println!();

    demo_spawn_basic();
    demo_join_handle();
    demo_move_semantics();
    demo_scoped_threads();
    demo_thread_builder();
    demo_sleep_yield();
    demo_send_sync();
    demo_thread_local_storage();

    println!();
    println!("═══ Summary ═══");
    println!("✓ thread::spawn: create threads with closures");
    println!("✓ JoinHandle::join(): wait for thread, get result");
    println!("✓ move semantics: threads must own their data");
    println!("✓ thread::scope: scoped threads can borrow data");
    println!("✓ Thread::Builder: name, stack size, priority");
    println!("✓ sleep(): deschedule thread; yield_now(): cooperative");
    println!("✓ Send: transfer ownership; Sync: share references");
    println!("✓ Rc<T> is not Send (use Arc<T> for threads)");
    println!("✓ thread_local!: per-thread data, no synchronization");
}
