# Benchmarking in Rust

> *"Measure before you optimize. Without data, you're guessing."*

## Overview

Benchmarking is the practice of measuring code performance to guide optimization decisions. Rust's zero-cost abstractions mean your code is often fast by default, but benchmarking helps identify actual bottlenecks.

## Tools

### Criterion

The standard benchmarking library for Rust. Provides statistical analysis, regression detection, and HTML reports.

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        n => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn bench_fib(c: &mut Criterion) {
    c.bench_function("fibonacci 20", |b| b.iter(|| fibonacci(black_box(20))));
}

criterion_group!(benches, bench_fib);
criterion_main!(benches);
```

### Key Concepts

- **black_box**: Prevents the compiler from optimizing away your benchmark
- **Warm-up**: Runs the code several times before measuring
- **Iterations**: Criterion auto-selects iteration count
- **Statistical significance**: Compares against baseline

### Running Benchmarks

```bash
cargo bench                     # Run all benchmarks
cargo bench -- "fib"            # Filter benchmarks
open target/criterion/report/   # View HTML report
```

## Common Mistakes

- Benchmarking debug builds
- Not using black_box
- Measuring I/O-bound operations incorrectly
- Benchmarking without warmup
- Drawing conclusions from single runs

## Keywords

benchmarking, criterion, performance, profiling, black_box, measurement, regression, optimization
