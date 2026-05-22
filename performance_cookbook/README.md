# Rust Performance Cookbook

> *"Make it work, make it right, make it fast. In that order. And measure before you optimize."*

A practical guide to profiling, benchmarking, and optimizing Rust code. Covers tools, techniques, and the common optimization patterns used in production Rust systems.

---

## Table of Contents

- [Profiling Tools](#profiling-tools)
- [Criterion Benchmarking](#criterion-benchmarking)
- [Common Optimization Patterns](#common-optimization-patterns)
- [Allocation Reduction](#allocation-reduction)
- [Cache-Friendly Code](#cache-friendly-code)
- [Inlining](#inlining)
- [Compiler Optimization Flags](#compiler-optimization-flags)
- [When NOT to Optimize](#when-not-to-optimize)

---

## Profiling Tools

### perf (Linux)

```bash
# Record CPU samples
perf record --call-graph dwarf ./target/release/my_program

# View report
perf report

# Annotate specific function
perf annotate my_hot_function

# Show top callers
perf top -p $(pgrep my_program)
```

### Flamegraphs

```toml
[dependencies]
# Install the tool:
# cargo install flamegraph
```

```bash
# Generate flamegraph
cargo flamegraph

# With specific binary
cargo flamegraph --bin my_binary

# With arguments
cargo flamegraph -- my_program --arg1 value1

# Root-only flamegraph
cargo flamegraph --root

# Output to specific file
cargo flamegraph -o my_flamegraph.svg
```

### samply (macOS/Linux)

```bash
# Install
cargo install samply

# Profile
samply record ./target/release/my_program

# This opens a Firefox Profiler UI in the browser
```

### Instruments (macOS)

```bash
# Build with debug symbols
cargo build --release

# Record with Xcode Instruments
xcrun xctrace record --template "Time Profiler" \
    --output trace.trace \
    --launch target/release/my_program

# Open
open trace.trace
```

### Custom Profiling with std::time

```rust
use std::time::{Duration, Instant};

struct Timer {
    name: &'static str,
    start: Instant,
}

impl Timer {
    fn new(name: &'static str) -> Self {
        Timer { name, start: Instant::now() }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        let elapsed = self.start.elapsed();
        println!("TIMER {}: {:?}", self.name, elapsed);
    }
}

fn main() {
    let _t = Timer::new("main");
    // ... your code
}
```

### Measure hot paths precisely

```rust
use std::time::Instant;

fn measure<F: FnOnce() -> T, T>(name: &str, iterations: u32, f: F) -> T {
    let start = Instant::now();
    let result = f();
    let elapsed = start.elapsed();
    println!("{name}: {elapsed:?} total, {:?} avg", elapsed / iterations);
    result
}
```

---

## Criterion Benchmarking

### Setup

```toml
[dev-dependencies]
criterion = { version = "0.5", features = ["html_reports"] }

[[bench]]
name = "my_benchmark"
harness = false
```

### Basic Benchmark

```rust
// benches/my_benchmark.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn fibonacci(n: u64) -> u64 {
    match n {
        0 | 1 => n,
        n => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("fib 20", |b| b.iter(|| fibonacci(black_box(20))));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
```

### Parameterized Benchmarks

```rust
use criterion::{BenchmarkId, Criterion, black_box};

fn bench_sorts(c: &mut Criterion) {
    let mut group = c.benchmark_group("sort");
    
    for size in [100, 1000, 10_000].iter() {
        group.bench_with_input(
            BenchmarkId::new("vec_sort", size),
            size,
            |b, &size| {
                let mut v: Vec<i64> = (0..size).map(|_| rand::random()).collect();
                b.iter(|| v.sort());
            },
        );
    }
    group.finish();
}
```

### Comparing Implementations

```rust
use criterion::{Criterion, black_box};

fn bench_comparison(c: &mut Criterion) {
    let data = (0..1000).collect::<Vec<i32>>();
    
    c.bench_function("for_loop", |b| {
        b.iter(|| {
            let mut sum = 0;
            for x in &data {
                sum += black_box(*x);
            }
            sum
        })
    });

    c.bench_function("iterator", |b| {
        b.iter(|| data.iter().map(|x| black_box(*x)).sum::<i32>())
    });
}
```

### Running Benchmarks

```bash
cargo bench                 # Run all benchmarks
cargo bench -- fib          # Run benchmarks matching "fib"
cargo bench -- --profile-time 5  # Profile each bench for 5 seconds

# Generate HTML reports (with html_reports feature)
open target/criterion/report/index.html
```

### Baseline Comparison

```bash
# Save baseline
cargo bench -- --save-baseline current

# After changes
cargo bench -- --baseline current

# Compare two baselines
cargo bench -- --baseline old --baseline new
```

---

## Common Optimization Patterns

### 1. Replace HashMap with Vec for Small N

```rust
// BAD: HashMap overhead for small sets
use std::collections::HashMap;
fn lookup(map: &HashMap<u32, &str>, key: u32) -> Option<&str> {
    map.get(&key).copied()
}

// GOOD: Linear search in Vec is faster for < 50 elements
fn lookup_small<'a>(pairs: &'a [(u32, &'a str)], key: u32) -> Option<&'a str> {
    pairs.iter().find(|&&(k, _)| k == key).map(|&(_, v)| v)
}
```

### 2. Pre-allocate Collections

```rust
// BAD: reallocating multiple times
fn build_vec_bad(n: usize) -> Vec<i32> {
    let mut v = Vec::new();
    for i in 0..n {
        v.push(i);
    }
    v
}

// GOOD: allocate once
fn build_vec_good(n: usize) -> Vec<i32> {
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        v.push(i);
    }
    v
}
```

### 3. Use Iterators Instead of Indexing

```rust
// BAD: bounds checks on every access
fn sum_bad(v: &[i32]) -> i32 {
    let mut sum = 0;
    for i in 0..v.len() {
        sum += v[i];
    }
    sum
}

// GOOD: iterator skips bounds checks
fn sum_good(v: &[i32]) -> i32 {
    v.iter().sum()
}

// Even better: use chunks for cache efficiency
fn sum_chunks(v: &[i32]) -> i32 {
    v.chunks(4).map(|chunk| chunk.iter().sum::<i32>()).sum()
}
```

### 4. Avoid String Allocation in Hot Paths

```rust
// BAD: allocates new String every call
fn format_bad(name: &str, value: i32) -> String {
    format!("{name}: {value}")
}

// GOOD: write to existing buffer
fn format_good(name: &str, value: i32, buf: &mut String) {
    use std::fmt::Write;
    write!(buf, "{name}: {value}").unwrap();
}
```

### 5. Use Small Integer Types

```rust
// BAD: using i64 when i32 suffices
fn process_ids(ids: &[i64]) -> i64 {
    ids.iter().sum()
}

// GOOD: use smallest type that fits
fn process_ids_optimized(ids: &[i32]) -> i32 {
    ids.iter().sum()
}
// i32 is faster on 64-bit due to cache efficiency
```

### 6. Reverse Iteration

```rust
// Some operations are faster when iterating backward
// e.g., Vec::remove swaps with last element
fn remove_if<T>(v: &mut Vec<T>, mut pred: impl FnMut(&T) -> bool) {
    let mut i = v.len();
    while i > 0 {
        i -= 1;
        if pred(&v[i]) {
            v.swap_remove(i);
        }
    }
}
```

### 7. Use match Instead of Trait Objects

```rust
// BAD: dynamic dispatch overhead
fn process_dyn(handlers: &[&dyn Handler]) {
    for h in handlers {
        h.handle();
    }
}

// GOOD: static dispatch with enum
enum HandlerKind { A, B, C }
fn process_enum(handlers: &[HandlerKind]) {
    for h in handlers {
        match h {
            HandlerKind::A => { /* handle A */ }
            HandlerKind::B => { /* handle B */ }
            HandlerKind::C => { /* handle C */ }
        }
    }
}
```

---

## Allocation Reduction

### Track Allocations

```rust
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering};

struct CountingAllocator;
static ALLOC_COUNT: AtomicU64 = AtomicU64::new(0);
static DEALLOC_COUNT: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        System.alloc(layout)
    }
    
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        DEALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        System.dealloc(ptr, layout);
    }
}

#[global_allocator]
static ALLOC: CountingAllocator = CountingAllocator;

fn main() {
    println!("Allocations so far: {}", ALLOC_COUNT.load(Ordering::Relaxed));
    let _v = vec![1, 2, 3];
    println!("After vec: {}", ALLOC_COUNT.load(Ordering::Relaxed));
}
```

### Reuse Buffers

```rust
// BAD: new allocation on every call
fn process_lines_bad(lines: &[&str]) {
    for line in lines {
        let mut result = String::new();
        // process line into result
    }
}

// GOOD: reuse buffer
fn process_lines_good(lines: &[&str]) {
    let mut result = String::new();
    for line in lines {
        result.clear();
        // process line into result
    }
}
```

### Arena Allocation with typed-arena

```toml
[dependencies]
typed-arena = "2"
```

```rust
use typed_arena::Arena;

struct Node<'a> {
    value: i32,
    children: Vec<&'a Node<'a>>,
}

fn build_tree() {
    let arena = Arena::new();
    
    let root = arena.alloc(Node {
        value: 1,
        children: vec![],
    });
    
    let child = arena.alloc(Node {
        value: 2,
        children: vec![],
    });
    // All nodes live as long as the arena — no individual deallocation
}
```

### Bump Allocation with bumpalo

```toml
[dependencies]
bumpalo = "3"
```

```rust
use bumpalo::Bump;

fn process_items() {
    let bump = Bump::new();
    let mut items = bumpalo::collections::Vec::new_in(&bump);
    
    for i in 0..1000 {
        items.push(i);
    }
    // Everything deallocated at once when bump is dropped
}
```

### Cow (Clone-on-Write)

```rust
use std::borrow::Cow;

fn process<'a>(s: impl Into<Cow<'a, str>>) -> Cow<'a, str> {
    let s = s.into();
    if s.contains("bad") {
        // Allocate only if modification is needed
        Cow::Owned(s.replace("bad", "good"))
    } else {
        // No allocation — borrows original
        s
    }
}
```

---

## Cache-Friendly Code

### Memory Layout Matters

```rust
// BAD: jumping between struct fields (pointer chasing)
struct BadLayout {
    data: Box<[u8; 64]>,
    enabled: bool,
}

// GOOD: related data is contiguous
struct GoodLayout {
    data: [u8; 64],
    enabled: bool,
}
```

### Struct of Arrays vs Array of Structs

```rust
// Array of Structs (AoS) — default in Rust
struct Particle {
    x: f32, y: f32, z: f32,
    vx: f32, vy: f32, vz: f32,
    mass: f32,
}
fn process_aos(particles: &[Particle]) {
    // Bad cache behavior: reading x,y,z,vx,vy,vz,mass then jumping
    for p in particles {
        // ...
    }
}

// Struct of Arrays (SoA) — cache-friendly
struct Particles {
    x: Vec<f32>, y: Vec<f32>, z: Vec<f32>,
    vx: Vec<f32>, vy: Vec<f32>, vz: Vec<f32>,
    mass: Vec<f32>,
}
fn process_soa(particles: &Particles) {
    // Good: contiguous memory access
    for i in 0..particles.x.len() {
        let pos_x = particles.x[i]; // cache line holds adjacent x values
    }
}
```

### Prefetching

```rust
// Hint to CPU to prefetch data
use std::arch::x86_64::_mm_prefetch;

fn prefetch_example(data: &[u8], index: usize) {
    unsafe {
        // Prefetch next cache line
        _mm_prefetch(
            data.as_ptr().add(index + 64) as *const i8,
            0, // _MM_HINT_T0
        );
    }
}
```

### Loop Interchange

```rust
// BAD: iterating over inner dimension first
fn row_major_bad(matrix: &[[f64; 1024]; 1024]) -> f64 {
    let mut sum = 0.0;
    for i in 0..1024 {
        for j in 0..1024 {
            sum += matrix[j][i]; // accessing column, not row
        }
    }
    sum
}

// GOOD: iterating over outer dimension first
fn row_major_good(matrix: &[[f64; 1024]; 1024]) -> f64 {
    let mut sum = 0.0;
    for i in 0..1024 {
        for j in 0..1024 {
            sum += matrix[i][j]; // accessing row (contiguous in memory)
        }
    }
    sum
}
```

### Align Hot Data to Cache Lines

```rust
// Ensure frequently-accessed data doesn't share cache line with modified data
#[repr(align(64))]
struct AlignedData {
    value: u64,
}

use std::sync::atomic::{AtomicU64, Ordering};

struct PaddedCounter {
    // Each field on its own cache line (64 bytes)
    counter1: AtomicU64,
    _pad1: [u8; 56], // pad to 64 bytes
    counter2: AtomicU64,
    _pad2: [u8; 56],
}
```

---

## Inlining

### Control Inlining

```rust
// Suggest inlining (compiler may ignore)
#[inline]
fn small_hot_function(x: i32) -> i32 {
    x * 2 + 1
}

// Always inline (use sparingly)
#[inline(always)]
fn always_inline_this(x: i32) -> i32 {
    x + 1
}

// Never inline
#[inline(never)]
fn debug_function(x: i32) -> i32 {
    println!("Called with {x}");
    x
}
```

### Inline Heuristics

```rust
// Functions that are good candidates for #[inline]:
// 1. Very small (2-3 instructions)
// 2. Called from a single location
// 3. In a hot loop
// 4. Generic functions (monomorphized differently per call site)

// Functions NOT to inline:
// 1. Large (> 50 instructions)
// 2. Error paths
// 3. Functions called from many different locations
// 4. Recursive functions
```

### Checking What's Inlined

```bash
# Check if function was inlined
cargo rustc --release -- --emit asm -C "llvm-args=-print-after-all"

# Or use objdump
objdump -d target/release/my_binary | grep "my_function"

# With cargo-asm
cargo asm my_function
```

---

## Compiler Optimization Flags

### Profile-Guided Optimization (PGO)

```bash
# Step 1: Build with instrumentation
RUSTFLAGS="-Cprofile-generate=/tmp/pgo-data" cargo build --release

# Step 2: Run the instrumented binary (generate real-world profile)
./target/release/my_binary --with-typical-workload

# Step 3: Rebuild with profile data
RUSTFLAGS="-Cprofile-use=/tmp/pgo-data -Cllvm-args=-pgo-warn-missing-function" \
    cargo build --release
```

### Basic Flags

```toml
# Cargo.toml
[profile.release]
opt-level = 3           # Maximum optimization
lto = "fat"             # Link-time optimization
codegen-units = 1       # Single codegen unit (inlines more)
debug = false           # No debug symbols
strip = "symbols"       # Strip binary (reduces size)

[profile.release.build-override]
# Optimize build scripts less
opt-level = 0
```

### Target-Specific Flags

```toml
# .cargo/config.toml
[target.'cfg(target_os = "linux")']
rustflags = ["-C", "target-cpu=native"]

[target.'cfg(target_os = "macos")']
rustflags = ["-C", "target-cpu=native"]

# Or specific targets
[target.x86_64-unknown-linux-gnu]
rustflags = ["-C", "target-feature=+avx2,+fma,+sse4.2"]
```

### Profile-Guided LTO

```toml
[profile.release]
lto = "fat"    # Most aggressive LTO
# lto = "thin" # Good balance of compile time / performance
# lto = true   # Default LTO
```

### CPU Feature Detection

```rust
#[cfg(target_feature = "avx2")]
fn optimized_path() {
    // Use AVX2 intrinsics
}

#[cfg(not(target_feature = "avx2"))]
fn fallback_path() {
    // Safe fallback
}

fn main() {
    // Runtime detection
    if std::is_x86_feature_detected!("avx2") {
        optimized_path();
    } else {
        fallback_path();
    }
}
```

---

## When NOT to Optimize

### The 90/10 Rule

90% of execution time is spent in 10% of the code. Focus optimization effort on that 10%.

```rust
// DON'T optimize this:
fn parse_config(path: &str) -> Config {
    // Called once at startup
    // Even if slow, it doesn't matter
}

// DO optimize this:
fn process_request(request: Request) -> Response {
    // Called thousands of times per second
    // Every microsecond matters
}
```

### Measurement-Driven Optimization

```rust
// Strategy:
// 1. Profile to find hot spots
// 2. Benchmark specific optimization ideas
// 3. Only keep improvements that show measurable gains
// 4. Repeat

fn optimization_flow() {
    // Step 1: Profile
    perf record ./binary
    
    // Step 2: Create benchmark
    cargo bench
    
    // Step 3: Try optimization
    // Step 4: Re-benchmark
    // Step 5: Did it improve? If not, revert.
}
```

### Premature Optimization Checklist

Ask yourself before optimizing:

- [ ] Have I measured the current performance?
- [ ] Is this code in a hot path (>5% of execution time)?
- [ ] Will the optimization make the code harder to maintain?
- [ ] Have I tried the simplest solution first?
- [ ] Is the performance gain worth the complexity cost?
- [ ] Does the profiler agree this is a bottleneck?

If you answered "no" to any of the first two, **stop optimizing**.

### When Readability Wins

```rust
// Optimized but unreadable
fn sum_squares_optimized(data: &[f64]) -> f64 {
    unsafe {
        data.as_ptr()
            .iter()
            .step_by(4)
            .fold(0.0f64, |acc, chunk| {
                let c = std::mem::transmute::<[f64; 4], __m256d>(*chunk);
                let s = _mm256_add_pd(_mm256_mul_pd(c, c), _mm256_set1_pd(acc));
                _mm256_cvtsd_f64(s)
            })
    }
}

// Readable (and probably fast enough)
fn sum_squares_readable(data: &[f64]) -> f64 {
    data.iter().map(|x| x * x).sum()
}

// If readable version passes performance requirements, STOP.
// Only optimize further when the profiler shows a real bottleneck.
```

### Optimization by Removing Code

```rust
// The fastest code is code that doesn't exist.

// BAD: unnecessary abstraction
fn process_config(config: &HashMap<String, String>) -> Option<i32> {
    config.get("timeout")
        .and_then(|v| v.parse().ok())
        .or(Some(30))
}

// GOOD: if you only ever need one config
fn get_timeout() -> i32 {
    std::env::var("TIMEOUT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30)
}
// No HashMap allocation, no string copies, simple
```

---

## Performance Checklist

### Before Optimizing
- [ ] Profile to identify actual bottlenecks
- [ ] Set up benchmarks with Criterion
- [ ] Establish baseline performance numbers
- [ ] Check if the bottleneck is I/O or CPU bound

### General Optimizations
- [ ] Build with `--release` and LTO
- [ ] Set `codegen-units = 1` in release profile
- [ ] Enable `target-cpu=native`
- [ ] Remove `debug` symbols from release builds
- [ ] Consider PGO if performance is critical

### Memory Optimizations
- [ ] Pre-allocate collections with `with_capacity`
- [ ] Reuse buffers instead of re-allocating
- [ ] Consider arena/bump allocators for hotspots
- [ ] Use `Cow` to avoid unnecessary clones
- [ ] Use `SmallVec` for small collections

### Code Optimizations
- [ ] Replace trait objects with enums where dispatch is known
- [ ] Use iterators over indexed loops (they optimize better)
- [ ] Mark hot small functions with `#[inline]`
- [ ] Move allocations out of loops
- [ ] Use match instead of dynamic dispatch

### Data Layout Optimizations
- [ ] Profile for cache misses
- [ ] Consider SoA vs AoS layout
- [ ] Align hot data to cache lines
- [ ] Use `repr(C)` only when necessary (prevents reordering)

### When to Stop
- [ ] The performance requirement is met
- [ ] The optimization makes code significantly harder to maintain
- [ ] The hot path is in a dependency you can't easily change
- [ ] You've spent more time optimizing than it would take to buy better hardware

---

*The best optimization is often the one you don't make. Measure twice, optimize once. And always remember: correctness first, performance second, readability third.*
