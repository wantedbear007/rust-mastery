# Rust Debugging Cookbook

> *"Debugging is twice as hard as writing the code in the first place. Therefore, if you write the code as cleverly as possible, you are, by definition, not smart enough to debug it."* — Brian Kernighan

A practical collection of debugging techniques, tools, and patterns for Rust development.

---

## Table of Contents

- [dbg! Macro](#dbg-macro)
- [println Debugging](#println-debugging)
- [Logging with log/tracing](#logging-with-logtracing)
- [Rust Analyzer Debugging](#rust-analyzer-debugging)
- [LLDB/GDB Setup](#lldbgdb-setup)
- [Debugging Multithreaded Code](#debugging-multithreaded-code)
- [Debugging Async Code](#debugging-async-code)
- [Memory Debugging](#memory-debugging)
- [Sanitizers](#sanitizers)
- [MIRI: Undefined Behavior Detection](#miri-undefined-behavior-detection)
- [Reverse Debugging](#reverse-debugging)

---

## `dbg!` Macro

The `dbg!` macro prints a value with its file, line number, and expression back to stderr. It returns the value, so you can insert it inline without restructuring code.

### Basic Usage

```rust
fn main() {
    let x = 42;
    let y = dbg!(x * 2); // prints: [src/main.rs:4] x * 2 = 84
    dbg!(y);
}
```

### Inline Debugging

```rust
fn complex_calculation(data: &[i32]) -> i32 {
    data.iter()
        .map(|x| x * 2)
        .filter(|x| dbg!(*x) > 10)  // see each filtered value
        .sum()
}

// Or debug entire chains:
let result: Vec<_> = data.iter()
    .map(|x| x * 2)
    .inspect(|x| println!("after map: {x}")) // inspect is like dbg for iterators
    .filter(|x| *x > 10)
    .collect();
```

### Conditional Debugging

```rust
fn process_items(items: &[i32]) {
    for (i, item) in items.iter().enumerate() {
        // Only debug specific iteration
        if i == 5 {
            dbg!(item);
        }
        // Or debug based on value
        if *item > 1000 {
            dbg!(item);
        }
    }
}
```

### Ownership-Aware Debugging

```rust
fn main() {
    let s = String::from("hello");
    // dbg! returns ownership, so this works:
    let t = dbg!(s); // s is moved into dbg!, then returned
    println!("{t}"); // OK: t owns the string
}
```

### Multiple Values

```rust
fn main() {
    let (a, b, c) = (1, 2, 3);
    // Debug multiple values by passing a tuple
    dbg!((a, b, c));
    // Output: [src/main.rs:6] (a, b, c) = (1, 2, 3)
}
```

---

## println Debugging

When `dbg!` isn't enough, structured println statements give you full control.

### Custom Debug Implementations

```rust
use std::fmt;

struct ComplexType {
    id: u32,
    data: Vec<u8>,
    metadata: Option<String>,
}

impl fmt::Debug for ComplexType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ComplexType")
            .field("id", &self.id)
            .field("data_len", &self.data.len())
            .field("metadata", &self.metadata)
            .finish()
    }
}
```

### Timestamped Debug Output

```rust
fn debug_log(message: &str) {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    eprintln!("[{:>10.3}] {}", now.as_secs_f64(), message);
}

fn main() {
    debug_log("Starting server");
    // ...
    debug_log("Connection accepted");
}
```

### Debug Guards

```rust
struct DebugGuard {
    name: String,
    start: std::time::Instant,
}

impl DebugGuard {
    fn new(name: &str) -> Self {
        eprintln!(">> Entering: {name}");
        DebugGuard {
            name: name.to_string(),
            start: std::time::Instant::now(),
        }
    }
}

impl Drop for DebugGuard {
    fn drop(&mut self) {
        let elapsed = self.start.elapsed();
        eprintln!("<< Exiting: {} ({:?})", self.name, elapsed);
    }
}

fn expensive_function() {
    let _guard = DebugGuard::new("expensive_function");
    std::thread::sleep(std::time::Duration::from_millis(100));
}
```

---

## Logging with log/tracing

### Setup with env_logger

```toml
[dependencies]
log = "0.4"
env_logger = "0.11"
```

```rust
use log::{info, warn, error, debug};

fn main() {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info")
    ).init();

    info!("Application started");
    debug!("This won't appear with default filter");
    warn!("Something suspicious happened");
    error!("Something failed: {}", "connection timeout");
}
```

### Run with log levels

```bash
RUST_LOG=debug cargo run
RUST_LOG=my_crate=trace,other_crate=warn cargo run
RUST_LOG=info cargo run 2>&1 | tee output.log
```

### Tracing Setup

```rust
use tracing::{info, debug, warn, error, instrument};
use tracing_subscriber::EnvFilter;

#[instrument]
fn process_user(user_id: u32) {
    info!("Processing user");
    debug!(user_id, "Starting processing");
    std::thread::sleep(std::time::Duration::from_millis(10));
    warn!("User has incomplete profile");
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_file(true)
        .with_line_number(true)
        .init();

    process_user(42);
}
```

### Tracing Spans for Async

```rust
#[tracing::instrument(skip(db_pool))]
async fn query_user(db_pool: &sqlx::PgPool, user_id: u32) -> Result<User, Error> {
    info!("Querying user");
    // Span will track this async operation
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_one(db_pool)
        .await?;
    Ok(user)
}
```

---

## Rust Analyzer Debugging

### VS Code Launch Configuration

```jsonc
{
    "version": "0.2.0",
    "configurations": [
        {
            "name": "Debug Rust",
            "type": "lldb",
            "request": "launch",
            "program": "${workspaceFolder}/target/debug/${workspaceRootFolderName}",
            "args": [],
            "cwd": "${workspaceFolder}",
            "preLaunchTask": "cargo build",
            "sourceLanguages": ["rust"]
        },
        {
            "name": "Debug tests",
            "type": "lldb",
            "request": "launch",
            "program": "${workspaceFolder}/target/debug/deps/...",
            "args": [],
            "cwd": "${workspaceFolder}"
        }
    ]
}
```

### Debugging Tests in VS Code

```jsonc
// tasks.json
{
    "tasks": [{
        "type": "cargo",
        "command": "test",
        "args": ["--test", "integration_test", "--", "test_name"],
        "problemMatcher": ["$rustc"],
        "group": "test",
        "label": "cargo test debug"
    }]
}
```

### CodeLLDB Features

```rust
// Conditional breakpoints
if x > 1000 { println!("BREAK HERE"); }

// Logpoints (print without stopping)
// In VS Code: Right-click -> Add Logpoint
// "{x} is being modified"
```

---

## LLDB/GDB Setup

### Installing Debuggers

```bash
# macOS (LLDB is built-in)
# Install rust-lldb wrapper
rustup component add rust-lldb

# Linux
sudo apt install lldb gdb

# Verify
rust-lldb --version
```

### Basic LLDB Commands

```bash
# Start debugging
rust-lldb target/debug/my_program

# Set breakpoint
(lldb) b src/main.rs:42
(lldb) breakpoint set --name main

# Run
(lldb) run
(lldb) run -- --with-args

# Step through
(lldb) step        # step into
(lldb) next        # step over
(lldb) finish      # step out
(lldb) continue    # continue execution

# Inspect
(lldb) frame variable   # show local variables
(lldb) expr x           # evaluate expression
(lldb) print x          # print variable
(lldb) p x              # shorthand
(lldb) po x             # print object (debug description)

# Backtrace
(lldb) bt              # backtrace
(lldb) thread backtrace
(lldb) frame select 3  # select frame 3

# Disassembly
(lldb) disassemble --frame
(lldb) register read
```

### Debugging Release Builds

```toml
# Cargo.toml
[profile.release]
debug = true  # Include debug symbols in release build
```

```bash
cargo build --release
rust-lldb target/release/my_program
```

### LLDB Pretty Printers

```lldb
# ~/.lldbinit
command script import /path/to/rust/src/etc/lldb_rust_formatters.py
type summary add --summary-string "len=${var.length}" Vec
```

---

## Debugging Multithreaded Code

### Thread Sanitizer

```bash
RUSTFLAGS="-Z sanitizer=thread" cargo run --target x86_64-unknown-linux-gnu
```

For macOS:

```bash
RUSTFLAGS="-Z sanitizer=thread" cargo +nightly run --target x86_64-apple-darwin
```

### Thread Identification in Logs

```rust
use std::thread;
use log::info;

fn main() {
    env_logger::init();
    
    let handle = thread::Builder::new()
        .name("worker-1".into())
        .spawn(|| {
            info!("Hello from worker thread");
            // Log output shows: [INFO worker-1] Hello from worker thread
        }).unwrap();
    
    handle.join().unwrap();
}
```

### Diagnosing Deadlocks

```rust
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

fn main() {
    let data1 = Arc::new(Mutex::new(0));
    let data2 = Arc::new(Mutex::new(0));

    let d1 = Arc::clone(&data1);
    let d2 = Arc::clone(&data2);
    let h1 = thread::spawn(move || {
        let _a = d1.lock().unwrap();
        thread::sleep(Duration::from_millis(10));
        let _b = d2.lock().unwrap(); // deadlock!
    });

    let d1 = Arc::clone(&data1);
    let d2 = Arc::clone(&data2);
    let h2 = thread::spawn(move || {
        let _b = d2.lock().unwrap();
        thread::sleep(Duration::from_millis(10));
        let _a = d1.lock().unwrap(); // deadlock!
    });
}
```

**Detection techniques:**
1. Use `parking_lot::Mutex` which detects deadlocks and panics
2. Set `RUST_BACKTRACE=1` and attach with `lldb` during hang
3. Use `std::sync::atomic::AtomicBool` with timeouts

### Debugging Thread Sanitizer Output

Thread sanitizer catches data races at runtime. Common fixes:

```
WARNING: ThreadSanitizer: data race (pid=12345)
  Write of size 4 at 0x... by thread T1:
    #0 my_function src/main.rs:42

  Previous read of size 4 at 0x... by thread T2:
    #0 my_function src/main.rs:50
```

**Fix:** Wrap in `Arc<Mutex<T>>`, use atomics, or restructure to avoid shared state.

---

## Debugging Async Code

### Tokio Console

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
console-subscriber = "0.4"
```

```rust
#[tokio::main]
async fn main() {
    console_subscriber::init();
    // Run with: TOKIO_CONSOLE_BIND=127.0.0.1:6669 cargo run
    // Then open: https://github.com/tokio-rs/console
    // or: cargo install tokio-console && tokio-console
}
```

### Tracking Task Lifecycle

```rust
use tracing::Instrument;

async fn background_worker() {
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        info!("Worker tick");
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().init();
    
    let span = tracing::info_span!("worker", id = 1);
    tokio::spawn(background_worker().instrument(span));
    
    tokio::time::sleep(Duration::from_secs(5)).await;
}
```

### Diagnosing Async Hangs

```rust
use tokio::time::{timeout, Duration};

async fn might_hang() {
    // If this hangs, timeout will catch it
    tokio::time::sleep(Duration::from_secs(10)).await;
}

#[tokio::main]
async fn main() {
    match timeout(Duration::from_secs(1), might_hang()).await {
        Ok(result) => println!("Completed: {result:?}"),
        Err(_) => eprintln!("Timed out!"),
    }
}
```

### Debugging Blocking in Async

```rust
// BAD: blocking the async runtime
async fn bad_handler() {
    std::thread::sleep(Duration::from_secs(5)); // blocks the entire thread!
}

// GOOD: use tokio::task::spawn_blocking
async fn good_handler() {
    let result = tokio::task::spawn_blocking(|| {
        std::thread::sleep(Duration::from_secs(5));
        42
    }).await.unwrap();
}
```

### Detecting Blocking Calls

```toml
[dependencies]
tokio = { version = "1", features = ["full", "rt"] }
```

Set environment variable:
```bash
TOKIO_THREAD_NAME=tokio-runtime-worker
```

Or use tokio-console to detect blocked tasks.

---

## Memory Debugging

### Tracking Allocations

```rust
#[global_allocator]
static ALLOC: tracking_allocator::TrackingAllocator<std::alloc::System> =
    tracking_allocator::TrackingAllocator::new(std::alloc::System);

fn main() {
    let stats = ALLOC.stats();
    println!("Total allocations: {}", stats.total_allocations);
    println!("Total deallocations: {}", stats.total_deallocations);
    println!("Current heap usage: {} bytes", stats.current_usage);
}
```

### Finding Memory Leaks

```rust
use std::alloc::{GlobalAlloc, Layout, System};

struct LeakDetector;
unsafe impl GlobalAlloc for LeakDetector {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = System.alloc(layout);
        // Track allocation
        eprintln!("ALLOC: {:p} size={} align={}", ptr, layout.size(), layout.align());
        ptr
    }
    
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // Track deallocation
        eprintln!("DEALLOC: {:p}", ptr);
        System.dealloc(ptr, layout);
    }
}

#[global_allocator]
static LEAK_DETECTOR: LeakDetector = LeakDetector;

fn main() {
    let _leaked = Box::into_raw(Box::new(42));
    // This allocation won't be freed — visible in log
}
```

### Using dhat-rs for Heap Profiling

```toml
[dependencies]
dhat = "0.3"
```

```rust
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn main() {
    let _profiler = dhat::Profiler::new_heap();
    
    let _v = vec![1, 2, 3, 4, 5];
    let _s = String::from("hello");
    
    // Report written to dhat-heap.json
    // View with: https://nnethercote.github.io/dh_view/dh_view.html
}
```

---

## Sanitizers

### Address Sanitizer (ASan)

Detects memory errors: use-after-free, buffer overflows, double-free.

```bash
# Linux
RUSTFLAGS="-Z sanitizer=address" cargo run --target x86_64-unknown-linux-gnu

# macOS
RUSTFLAGS="-Z sanitizer=address" cargo +nightly run --target x86_64-apple-darwin
```

### Thread Sanitizer (TSan)

Detects data races.

```bash
RUSTFLAGS="-Z sanitizer=thread" cargo +nightly run --target x86_64-unknown-linux-gnu
```

### Memory Sanitizer (MSan)

Detects reads of uninitialized memory.

```bash
RUSTFLAGS="-Z sanitizer=memory" cargo +nightly run --target x86_64-unknown-linux-gnu
```

### Leak Sanitizer (LSan)

Detects memory leaks.

```bash
RUSTFLAGS="-Z sanitizer=leak" cargo +nightly run --target x86_64-unknown-linux-gnu
```

### ControlFlow Integrity (CFI)

Detects control-flow hijacking.

```bash
RUSTFLAGS="-Z sanitizer=cfi" cargo +nightly run
```

---

## MIRI: Undefined Behavior Detection

MIRI is an interpreter for Rust's MIR that can detect many forms of undefined behavior.

### Setup

```bash
rustup +nightly component add miri
```

### Running MIRI

```bash
# Run with MIRI
cargo +nightly miri run

# Run tests with MIRI
cargo +nightly miri test

# Check specific test
cargo +nightly miri test -- my_test_name
```

### What MIRI Detects

```rust
// MIRI catches these:
fn main() {
    // 1. Creating invalid bool
    let _b: bool = unsafe { std::mem::transmute::<u8, bool>(2) };
    
    // 2. Unaligned reads (checked in strict mode)
    #[repr(packed)]
    struct Foo { x: i8, y: i32 }
    let f = Foo { x: 1, y: 2 };
    let _y = unsafe { std::ptr::read_unaligned(&f.y) }; // MIRI warns
    
    // 3. Out-of-bounds access
    let v = vec![1, 2, 3];
    let _ = v[10];
    
    // 4. Invalid pointer arithmetic
    let ptr = Box::into_raw(Box::new(42));
    let _ = unsafe { *ptr.offset(100) };
    
    // 5. Data races (with --Zmiri-disable-isolation)
}
```

### MIRI Configuration

```bash
# Run with specific tests
cargo +nightly miri test -- --test-threads=1

# Enable all checks
MIRIFLAGS="-Zmiri-strict-provenance" cargo +nightly miri run

# Enable data race detection (multithreaded)
MIRIFLAGS="-Zmiri-disable-isolation" cargo +nightly miri run

# Set time limit
MIRIFLAGS="-Zmiri-tag-raw-pointers" cargo +nightly miri run

# Track allocation
MIRIFLAGS="-Zmiri-track-pointer-tag=0x..." cargo +nightly miri run
```

---

## Reverse Debugging

### rr (Record and Replay)

`rr` records program execution and lets you debug backwards.

```bash
# Install rr
# macOS: brew install rr
# Linux: apt install rr

# Record execution
rr record ./target/debug/my_program

# Replay
rr replay

# In replay:
# rn — reverse next
# rs — reverse step
# rc — reverse continue
# r — continue, stop at breakpoint
```

### Using rr with Rust

```bash
# Record with rr
rr record cargo run

# Find the recording
rr replay -l  # list recordings
rr replay     # replay latest

# GDB-like commands, but with reverse execution
# Set breakpoint, run forward, then step backward
```

---

## Visual Debugging

### Graphviz for Data Structures

```rust
fn debug_graph<T: Debug>(data: &T) -> String {
    let mut output = String::from("digraph Debug {");
    // Build graph representation
    output.push_str("}");
    output
}
```

### Fluent Debug Output

```rust
struct TreeNode<T> {
    value: T,
    left: Option<Box<TreeNode<T>>>,
    right: Option<Box<TreeNode<T>>>,
}

impl<T: Debug> TreeNode<T> {
    fn debug_tree(&self, f: &mut fmt::Formatter<'_>, depth: usize) -> fmt::Result {
        writeln!(f, "{:width$}{:?}", "", self.value, width = depth * 2)?;
        if let Some(left) = &self.left {
            left.debug_tree(f, depth + 1)?;
        }
        if let Some(right) = &self.right {
            right.debug_tree(f, depth + 1)?;
        }
        Ok(())
    }
}
```

---

## Quick Reference Card

| Situation | Tool | Command |
|-----------|------|---------|
| Quick value inspection | `dbg!()` | `dbg!(x)` |
| Logging | tracing + EnvFilter | `RUST_LOG=debug cargo run` |
| Step-through debug | LLDB/CodeLLDB | `rust-lldb target/debug/foo` |
| Memory errors | ASan | `RUSTFLAGS="-Z sanitizer=address"` |
| Data races | TSan | `RUSTFLAGS="-Z sanitizer=thread"` |
| UB detection | MIRI | `cargo +nightly miri run` |
| Heap profiling | dhat | `#[global_allocator] static ALLOC: dhat::Alloc` |
| CPU profiling | perf/flamegraph | `cargo flamegraph` |
| Leak detection | LSan | `RUSTFLAGS="-Z sanitizer=leak"` |
| Async debugging | tokio-console | `cargo install tokio-console` |
| Reverse debugging | rr | `rr record cargo run` |
| Timeouts | tokio::timeout | `timeout(Duration, future)` |
| Concurrency testing | loom | `loom::model(|| ...)` |

---

*Debugging is a skill that improves with practice. The Rust compiler already catches most bugs at compile time — the remaining bugs are often subtle concurrency, logic, or performance issues. The tools in this cookbook will help you find them systematically.*
