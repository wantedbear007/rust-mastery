# Rust Memory Model

> *"Understanding memory is understanding Rust. The ownership rules are not arbitrary — they reflect the reality of how hardware works."*

This guide covers Rust's memory model from the ground up: how data is laid out in memory, what the compiler guarantees, and how to write code that is both correct and performant.

---

## Table of Contents

- [Stack vs Heap](#stack-vs-heap)
- [Memory Layout of Types](#memory-layout-of-types)
- [Alignment and Padding](#alignment-and-padding)
- [Layout of Enums](#layout-of-enums)
- [Memory Ordering](#memory-ordering)
- [Undefined Behavior](#undefined-behavior)
- [The `noalias` Attribute](#the-noalias-attribute)
- [LLVM Optimization and Aliasing](#llvm-optimization-based-on-aliasing)

---

## Stack vs Heap

### The Stack

The stack is a LIFO (Last In, First Out) data structure. Each function call pushes a "stack frame" containing local variables. When the function returns, the frame is popped.

**Characteristics:**
- **Fast:** allocation/deallocation is just a pointer bump — O(1)
- **Automatic:** managed by the compiler, no explicit freeing
- **Size-limited:** typically 1-8 MB per thread (configurable)
- **Deterministic:** allocation order matches call order

```rust
fn stack_example() {
    let x = 42;          // i32 goes on the stack (4 bytes)
    let y = 3.14;        // f64 goes on the stack (8 bytes)
    let z = [0u8; 1024]; // array on the stack (1024 bytes)
} // all values popped here
```

**Rust rules:**
- Types with known size at compile time go on the stack
- Moving a value copies stack bytes (for `Copy` types) or transfers ownership
- References are pointers on the stack pointing to data elsewhere

### The Heap

The heap is a dynamically allocated memory region. Data lives there until explicitly freed.

**Characteristics:**
- **Slower:** allocation requires finding free space (O(log n) typically)
- **Manual:** in Rust, heap memory is freed when the owning `Box`, `Vec`, `String`, etc. drops
- **Large:** limited only by available RAM
- **Flexible:** sizes can be dynamic, data can outlive the allocating function

```rust
fn heap_example() {
    let boxed = Box::new(42);         // i32 on heap, Box pointer on stack
    let string = String::from("hello"); // heap-allocated buffer
    let vec = vec![1, 2, 3, 4, 5];     // heap-allocated array

    // Layout:
    // Stack: [ptr to heap data | len | capacity]
    // Heap:  [1 | 2 | 3 | 4 | 5]
}
```

### Rust's Approach

Rust doesn't expose explicit stack vs heap choice (unlike C's `alloca` vs `malloc`). Instead:

| Type | Storage | Why |
|------|---------|-----|
| `i32`, `bool`, `f64`, `[u8; N]` | Stack | Fixed size at compile time |
| `Box<T>`, `String`, `Vec<T>` | Heap (pointer on stack) | Dynamic size |
| `&T`, `&mut T` | Stack (pointer) | References are stack-allocated |
| `dyn Trait` | Heap pointer + vtable pointer | Unsized, dynamic dispatch |

**Rule of thumb:** If you don't know the size at compile time, it goes on the heap. If you know the size and it's small, the stack is faster.

---

## Memory Layout of Types

### Primitive Types

```rust
println!("{}", std::mem::size_of::<i8>());   // 1
println!("{}", std::mem::size_of::<i16>());  // 2
println!("{}", std::mem::size_of::<i32>());  // 4
println!("{}", std::mem::size_of::<i64>());  // 8
println!("{}", std::mem::size_of::<i128>()); // 16
println!("{}", std::mem::size_of::<f32>());  // 4
println!("{}", std::mem::size_of::<f64>());  // 8
println!("{}", std::mem::size_of::<bool>()); // 1
println!("{}", std::mem::size_of::<char>()); // 4 (Unicode scalar value)
```

### Compound Types

```rust
// Tuple: size is sum of component sizes (with padding)
println!("{}", std::mem::size_of::<(i8, i32, i8)>()); // 12 (not 6!)

// Array: size is element_size * length
println!("{}", std::mem::size_of::<[i32; 4]>());     // 16
println!("{}", std::mem::size_of::<[i32; 0]>());     // 0 (ZST)

// Reference: pointer-sized (8 bytes on 64-bit)
println!("{}", std::mem::size_of::<&i32>());          // 8
println!("{}", std::mem::size_of::<&[i32]>());        // 16 (fat pointer: ptr + len)
println!("{}", std::mem::size_of::<&dyn Trait>());    // 16 (fat pointer: ptr + vtable)
```

### Struct Layout

By default, Rust lays out struct fields in an **unspecified** order (the compiler may reorder to minimize padding):

```rust
// Default layout (compiler may reorder)
struct DefaultLayout {
    a: i8,   // 1 byte
    b: i64,  // 8 bytes
    c: i8,   // 1 byte
}
// Size: 24 bytes (with padding)

// With #[repr(C)], layout follows C rules (field order preserved)
#[repr(C)]
struct CLayout {
    a: i8,   // offset 0, 1 byte
    // 7 bytes padding
    b: i64,  // offset 8, 8 bytes
    c: i8,   // offset 16, 1 byte
    // 7 bytes padding
}
// Size: 24 bytes (worst-case padding)

// Optimized order (manual)
struct Optimized {
    b: i64,  // offset 0, 8 bytes
    a: i8,   // offset 8, 1 byte
    c: i8,   // offset 9, 1 byte
    // 6 bytes padding
}
// Size: 16 bytes (saves 8 bytes!)
```

### Vec Layout

```rust
// Vec<T> on the stack (24 bytes on 64-bit):
// [pointer: 8 bytes] | [length: 8 bytes] | [capacity: 8 bytes]

let v = vec![1, 2, 3];
// Stack:  [0x1234... | 3 | 3]
// Heap:   [1 | 2 | 3 | _ | _ | _ | _ | _]  (actual capacity may be larger)
```

### String Layout

```rust
// String is essentially Vec<u8>:
// [pointer: 8 bytes] | [length: 8 bytes] | [capacity: 8 bytes]

let s = String::from("hello");
// Stack:  [0x5678... | 5 | 5]
// Heap:   [h | e | l | l | o]
```

---

## Alignment and Padding

### What is Alignment?

Every type has an **alignment** requirement — the address at which it's stored must be a multiple of that alignment.

```rust
println!("{}", std::mem::align_of::<i8>());  // 1
println!("{}", std::mem::align_of::<i32>()); // 4
println!("{}", std::mem::align_of::<i64>()); // 8
println!("{}", std::mem::align_of::<u128>()); // 16
```

**Why alignment matters:**
- CPU loads data most efficiently when it's aligned
- Misaligned access can be slower (on x64) or crash (on ARM)
- The compiler adds **padding bytes** between fields to satisfy alignment

### Padding Rules

1. Each field is placed at an offset that's a multiple of its alignment
2. Padding is added between fields to satisfy (1)
3. The total struct size is rounded up to a multiple of the most-aligned field

### Manual Alignment Control

```rust
// Packed: fields are not aligned (may be slower, uses less space)
#[repr(packed)]
struct Packed {
    x: i8,   // offset 0
    y: i64,  // offset 1 (unaligned! 7 bytes saved but may be slow)
}

// Aligned: increase alignment beyond default
#[repr(align(64))] // 64-byte alignment (useful for cache lines)
struct CacheLine {
    data: [u8; 64],
}

// Check alignment
println!("{}", std::mem::align_of::<CacheLine>()); // 64
```

### Size Calculation Example

```rust
struct Example {
    a: bool,   // 1 byte, align 1
    // 3 bytes padding
    b: i32,    // 4 bytes, align 4, offset 4
    c: i16,    // 2 bytes, align 2, offset 8
    // 6 bytes padding (to make total 16, multiple of 4)
}
// Total: 16 bytes
```

---

## Layout of Enums

### Simple Enums

```rust
enum Simple {
    A, B, C,
}
// Size: 1 byte (just discriminant: 0, 1, 2)
// Equivalent to C: enum Simple { A, B, C };
```

### Enums with Data

```rust
enum WithData {
    None,              // discriminant only
    Int(i32),          // discriminant + 4 bytes
    Text(String),      // discriminant + 24 bytes (String = ptr + len + cap)
}

// Memory layout (conceptually):
// [discriminant: 1 byte] | [padding: 7 bytes] | [data: 24 bytes (max variant)]
// Total: 32 bytes
```

### Discriminant Optimization

Rust performs **niche optimization** — if a variant has an "impossible" bit pattern, the compiler uses it for the discriminant:

```rust
// Option<&T> — size is 8 bytes (same as a pointer!)
// None is represented by a null pointer (niche)
// Some(&T) is a valid non-null pointer
println!("{}", std::mem::size_of::<Option<&i32>>());  // 8 (same as &i32)
println!("{}", std::mem::size_of::<Option<Box<i32>>>()); // 8 (same as Box<i32>)

// Option<bool> — size is 1 byte (uses niche in the byte)
// None = 2 (invalid bool value)
// Some(true) = 1
// Some(false) = 0
println!("{}", std::mem::size_of::<Option<bool>>());  // 1 (same as bool)

// NonNull<T> uses pointer provenance for niche
println!("{}", std::mem::size_of::<Option<NonNull<i32>>>()); // 8
```

### `#[repr(...)]` for Enums

```rust
// repr(C) gives predictable layout (C-style enum)
#[repr(C)]
enum Color {
    Red = 0,
    Green = 1,
    Blue = 2,
}

// repr(u8/i32/etc) sets the discriminant size
#[repr(u8)]
enum HttpStatus {
    Ok = 200,
    NotFound = 404,
    ServerError = 500,
}
println!("{}", std::mem::size_of::<HttpStatus>()); // 1

// repr(C, u8) for enums with data (tagged union)
#[repr(C, u8)]
enum Message {
    Quit,                 // tag 0, no data
    Move { x: i32, y: i32 }, // tag 1, 8 bytes data
    Write(String),        // tag 2, 24 bytes data
}
```

---

## Memory Ordering

Memory ordering specifies how atomic operations synchronize across threads. Rust exposes the same orderings as C++20.

### The Orderings

```rust
use std::sync::atomic::Ordering;

// Relaxed — no synchronization guarantees
// Only guarantees atomicity (no data races on this variable)
Ordering::Relaxed

// Acquire — for loads: prevents reordering of operations after this load
Ordering::Acquire

// Release — for stores: prevents reordering of operations before this store
Ordering::Release

// AcqRel — Acquire + Release (for read-modify-write operations)
Ordering::AcqRel

// SeqCst — Sequential consistency: global total order across all threads
Ordering::SeqCst
```

### When to Use Which

```rust
use std::sync::atomic::{AtomicBool, Ordering};

static DATA: AtomicBool = AtomicBool::new(false);
static READY: AtomicBool = AtomicBool::new(false);

// Thread 1
fn producer() {
    DATA.store(true, Ordering::Relaxed);
    READY.store(true, Ordering::Release);
}

// Thread 2
fn consumer() {
    while !READY.load(Ordering::Acquire) {}
    assert_eq!(DATA.load(Ordering::Relaxed), true); // guaranteed!
}
```

### Common Patterns

```rust
// Counter (only need atomicity, no ordering)
fn relaxed_counter(counter: &AtomicU64) -> u64 {
    counter.fetch_add(1, Ordering::Relaxed)
}

// Flag (need acquire/release for visibility)
fn set_flag(flag: &AtomicBool) {
    flag.store(true, Ordering::Release);
}
fn check_flag(flag: &AtomicBool) -> bool {
    flag.load(Ordering::Acquire)
}

// When in doubt (safest, but slowest)
fn safe_increment(counter: &AtomicU64) -> u64 {
    counter.fetch_add(1, Ordering::SeqCst)
}
```

### Performance Impact

On x86_64, Acquire/Release are free (x86 guarantees them). On ARM, they require memory barrier instructions. SeqCst requires full barriers on all architectures and is the most expensive.

---

## Undefined Behavior

Undefined Behavior (UB) means the compiler can assume certain conditions never occur. If they do, **anything can happen** — crash, wrong results, security vulnerabilities.

### What Causes UB in Rust

```rust
// 1. Data races (unsynchronized concurrent access)
static mut COUNTER: i32 = 0;

// 2. Dereferencing null/dangling pointers
unsafe {
    let p: *const i32 = std::ptr::null();
    println!("{}", *p); // UB!
}

// 3. Invalid aligned access
#[repr(packed)]
struct Misaligned { x: i32, y: i64 }
let m = Misaligned { x: 1, y: 2 };
let p = &m.y as *const i64;
// UB: unaligned read of i64

// 4. Violating reference aliasing rules
let mut x = 5;
let r = &mut x;
let q = &x; // Immutable reference while mutable one exists
// UB if either is used

// 5. Creating invalid values
// bool must be 0 or 1
let b: bool = unsafe { std::mem::transmute::<u8, bool>(42) }; // UB!

// 6. Breaking the FFI contract
extern "C" { fn strlen(s: *const i8) -> usize; }
unsafe { strlen(std::ptr::null()); } // UB (null to strlen)
```

### What Rust Guarantees

| Property | Safe Rust | Unsafe Rust |
|----------|-----------|-------------|
| No null pointer dereference | Guaranteed | Must be verified |
| No buffer overflow | Guaranteed | Must be verified |
| No data races | Guaranteed | Must be verified |
| No use-after-free | Guaranteed | Must be verified |
| Type safety | Guaranteed | Must be verified |
| No alignment violations | Guaranteed | Must be verified |

### Stacked Borrows

Stacked Borrows is Rust's aliasing model (still being formalized). It defines when references are valid:

```rust
let mut x = 5;

// Tag creation: &mut x creates a unique tag
let r1 = &mut x;

// Reborrow: &*r1 creates a child tag, r1 is "frozen"
let r2 = &*r1;

// Using r1 here would be UB (popping the stack)
```

---

## The `noalias` Attribute

`noalias` is an LLVM attribute that tells the optimizer a pointer is not aliased. In Rust, `&mut T` is implicitly `noalias`.

### What `noalias` Enables

```rust
// Rust's &mut T is LLVM's noalias
fn increment_all(slice: &mut [i32]) {
    for x in slice {
        *x += 1;
    }
    // LLVM knows the pointer doesn't alias, enabling:
    // - Vectorization
    // - Instruction reordering
    // - Loop unrolling
}
```

### Without `noalias`

In C/C++ without `restrict`, the compiler must assume pointer arguments may alias. This prevents optimizations like loop hoisting and vectorization. Rust's `&mut T` guarantees no aliasing, enabling LLVM to generate more efficient code.

```rust
// Rust with noalias:
fn add(a: &[i32], b: &[i32], c: &mut [i32]) {
    for i in 0..100 {
        c[i] = a[i] + b[i];
        // Compiler knows c doesn't overlap with a or b
        // Can keep a[i] in register
    }
}
```

### `noalias` and Unsafe Code

When writing unsafe code, you must manually ensure noalias:

```rust
unsafe fn copy_nonoverlapping<T>(src: *const T, dst: *mut T, count: usize) {
    // Caller guarantees src and dst don't overlap
    for i in 0..count {
        dst.add(i).write(src.add(i).read());
    }
}
```

---

## LLVM Optimization Based on Aliasing

LLVM uses alias analysis to enable powerful optimizations. The `noalias` information from `&mut T` and `&T` gives LLVM more freedom than C/C++ `restrict`.

### Type-Based Alias Analysis (TBAA)

```rust
fn process(typed: &mut f64, raw: &mut [u8]) {
    // LLVM knows typed (&mut f64) doesn't alias raw (&mut [u8])
    // because they have different types
    *typed = 3.14;
    raw[0] = 42;
    // Can reorder these operations freely
}
```

### Dead Store Elimination

```rust
fn dead_store_example(x: &mut i32) {
    *x = 10;          // stored
    *x = 20;          // stored (first store is dead — eliminated)
    println!("{x}");
}
// With noalias, LLVM eliminates the first store entirely
```

### Load Hoisting

```rust
fn loop_hoisting(data: &mut [i32]) {
    for i in 0..data.len() {
        // With noalias, data.len() is hoisted out of the loop
        // Without noalias, could be reloaded each iteration
    }
}
```

### Practical Impact

The aliasing guarantees in Rust can result in 2-10x speedups over equivalent C/C++ code in tight loops, particularly in numerical computing and data processing. This is one of Rust's hidden performance advantages — safe Rust gives the optimizer more information than unsafe C++.
