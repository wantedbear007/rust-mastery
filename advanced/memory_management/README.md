# Rust Memory Management

## Module Overview

This module explores Rust's memory management model beyond the basics of ownership and borrowing. You'll learn about custom allocators, arena allocation, memory mapping, and how to minimize allocation overhead in performance-critical code. While Rust's ownership system eliminates the need for a garbage collector, understanding the memory model deeply lets you write high-performance, allocation-conscious code.

## Theory

### The Stack vs The Heap

Rust gives you explicit control over memory allocation:

- **Stack** — Fast allocation/deallocation (just a pointer bump). Variables are dropped when they go out of scope. Limited in size (~8MB default per thread).
- **Heap** — Dynamic allocation via `Box`, `Vec`, `String`, etc. Slower but can grow at runtime. Must be explicitly freed (Rust does this automatically via `Drop`).

### The Global Allocator

Rust's heap allocations go through the global allocator, which defaults to the system allocator (`malloc`/`free` on Unix, `HeapAlloc`/`HeapFree` on Windows). You can replace it:

```rust
use std::alloc::System;

#[global_allocator]
static GLOBAL_ALLOCATOR: System = System;
```

Popular alternative allocators:

- **jemalloc** — Good for multi-threaded workloads, reduces fragmentation
- **mimalloc** — Fast, compact, developed at Microsoft
- **tcmalloc** — Google's allocator, good for large allocations

```rust
// Using mimalloc
use mimalloc::MiMalloc;

#[global_allocator]
static GLOBAL_ALLOCATOR: MiMalloc = MiMalloc;
```

### Custom Allocators (Nightly)

Rust's allocator API (`Allocator` trait) allows creating custom allocators for specific use cases:

```rust
#![feature(allocator_api)]

use std::alloc::{Allocator, Layout};
use std::ptr::NonNull;

struct BumpAllocator { /* ... */ }

unsafe impl Allocator for BumpAllocator {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, std::alloc::AllocError> {
        // bump pointer, no free needed
    }
    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        // no-op for bump allocators
    }
}
```

### Arena Allocation

An arena allocates memory in large chunks and frees everything at once (not individually). This is ideal for short-lived workloads like request processing:

```rust
use typed_arena::Arena;

let arena = Arena::new();

// Allocations from the arena — extremely fast
let a = arena.alloc(42);
let b = arena.alloc(String::from("hello"));

// When arena is dropped, all memory is freed at once
// No need to free 'a' and 'b' individually
```

### Memory Mapping (mmap)

For very large data, `mmap` maps files directly into virtual memory, avoiding read/write syscalls:

```rust
use std::fs::File;
use std::os::unix::io::AsRawFd;
use memmap2::Mmap;

let file = File::open("large_file.bin")?;
let mmap = unsafe { Mmap::map(&file)? };

// Access the file as a byte slice — no copying
let data: &[u8] = &mmap[..];

// Changes to the mmap are reflected on disk
```

### Memory Reuse with Vec and String

Reusing allocations avoids paying for repeated growth:

```rust
let mut buffer = String::with_capacity(1024);

for _ in 0..1000 {
    buffer.clear(); // keeps the allocated memory
    read_line_into(&mut buffer)?;
    process(&buffer);
}

// 1024 bytes allocated ONCE, reused 1000 times
```

## Common Mistakes

1. **Excessive small allocations** — Each `Box::new`, `Vec::push` (when growing), or `String::push` can allocate. Batch operations where possible.
2. **Not using capacity hints** — `Vec::with_capacity(n)` avoids repeated reallocation as the vector grows.
3. **Holding memory mapped files open too long** — `mmap` consumes virtual address space. Map only what you need.
4. **Thread-local allocation overhead** — The global allocator may contend across threads. Use per-thread arenas or thread-local allocators.
5. **Over-allocating with clone** — Prefer `Arc::clone` (just bumps a counter) over deep `Clone` for shared data.

## Memory Layout of Common Types

```rust
use std::mem::{size_of, align_of};

println!("u8: size={}, align={}", size_of::<u8>(), align_of::<u8>());
println!("u64: size={}, align={}", size_of::<u64>(), align_of::<u64>());
println!("Box<u8>: size={}", size_of::<Box<u8>>());
println!("Vec<u8>: size={}", size_of::<Vec<u8>>());
println!("String: size={}", size_of::<String>());
println!("Option<Box<u8>>: size={}", size_of::<Option<Box<u8>>>());
```

## Related Modules

- **pinning** — Pinning memory (Pin<P>) for self-referential types
- **arc_mutex** — Arc for shared ownership and reference counting
- **atomics** — Atomic operations for lock-free memory access
- **proc_macros** — Custom derive macros for memory-related traits

## Learning Outcomes

- Understand stack vs heap allocation in Rust
- Replace the global allocator with custom alternatives
- Use arena allocators for high-performance allocation patterns
- Memory-map files for zero-copy data access
- Minimize allocations in hot code paths
- Understand the memory layout of Rust types

## Interview Questions

1. What is the default stack size for a Rust thread? Can you change it?
2. How does Rust's global allocator work? How would you replace it?
3. What is arena allocation and when is it beneficial?
4. Compare `mmap` vs read/write syscalls. When would you use each?
5. What is the memory layout of `Vec<T>`? How much overhead does it have?
6. Why does `Option<Box<T>>` take the same space as `Box<T>` (pointer optimization)?
7. How does `with_capacity` help performance?

## Keywords

`allocator`, `global allocator`, `jemalloc`, `mimalloc`, `arena`, `typed_arena`, `bump allocator`, `mmap`, `memmap2`, `memory layout`, `stack`, `heap`, `allocation`, `deallocation`, `capacity`, `Vec::with_capacity`, `pointer optimization`, `NPO`, `memory reuse`, `zero-copy`
