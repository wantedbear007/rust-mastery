# Profiling Rust Applications

> *"Benchmarking tells you what's slow. Profiling tells you why."*

## Overview

Profiling analyzes a running program to identify performance bottlenecks. Unlike benchmarks which measure specific functions, profiling gives you a holistic view of where time is spent.

## Tools

### Perf (Linux)

```bash
# Record performance data
perf record --call-graph dwarf ./target/release/myapp

# View the report
perf report

# Generate flamegraph
perf script | stackcollapse-perf.pl | flamegraph.pl > flamegraph.svg
```

### Cargo Flamegraph

```bash
cargo flamegraph --bin myapp
# Produces flamegraph.svg in current directory
```

### Heap Profiling

```bash
# Using DHAT (Valgrind)
valgrind --tool=dhat ./target/debug/myapp
# View dhat.out.html for allocation hotspots
```

### Cache Profiling

```bash
valgrind --tool=cachegrind ./target/debug/myapp
cg_annotate cachegrind.out.*
```

## Interpreting Profiling Results

- **Flamegraphs**: Width = time spent, X-axis = functions on stack
- **Flat profiles**: List of functions sorted by total time
- **Call graphs**: Who calls whom and how often
- **Cache misses**: Where data is not in cache

## Common Bottlenecks

1. Excessive allocations (Vec growth, String concatenation)
2. Cache misses (poor data locality)
3. Lock contention (too much time in mutex)
4. System calls (too many I/O operations)
5. Serialization/deserialization overhead

## Keywords

profiling, perf, flamegraph, valgrind, dhat, cachegrind, bottleneck, performance, optimization, call graph, hotspot
