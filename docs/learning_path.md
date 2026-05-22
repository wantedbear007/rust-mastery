# Learning Path: From Rust Novice to Systems Engineer

> *"The only way to learn Rust is to write Rust. Then rewrite it. Then watch the compiler tell you why you're wrong. Then write it again."*

This document provides the exact sequencing for working through the Rust Mastery workspace. It includes estimated time commitments, skip recommendations for experienced developers, interleaving strategies, and assessment checkpoints.

---

## Quick Navigation

- [Phase 0: Environment Setup (1 hour)](#phase-0-environment-setup-1-hour)
- [Phase 1: Foundations (Week 1-2)](#phase-1-foundations-week-1-2)
- [Phase 2: Building Abstractions (Week 3-5)](#phase-2-building-abstractions-week-3-5)
- [Phase 3: Systems Programming (Week 6-8)](#phase-3-systems-programming-week-6-8)
- [Phase 4: Capstone Projects (Week 9-12)](#phase-4-capstone-projects-week-9-12)
- [Assessment Checkpoints](#assessment-checkpoints)
- [Interleaving Strategy](#interleaving-strategy)
- [When to Advance](#when-to-advance)

---

## Phase 0: Environment Setup (1 hour)

### Tasks
1. Install Rust via `rustup`
2. Configure your editor with `rust-analyzer`
3. Clone this repository
4. Verify `cargo check` passes
5. Read `rustc --help` and explore available flags
6. Install `cargo-watch` and `cargo-expand`

### Skip If
- You already have a working Rust environment with rust-analyzer

### Deliverable
`cargo run -p beginner-hello` prints "Hello, Rust Mastery!"

---

## Phase 1: Foundations (Week 1-2)

### Module 1: Variables, Types, and Functions
**⏱ 2 days | 📁 `beginner/variables/`**

Topics:
- `let`, `mut`, `const`, `static`
- Scalar types: `i8`, `u8`, `i16`, `u16`, `i32`, `u32`, `i64`, `u64`, `i128`, `u128`, `f32`, `f64`, `bool`, `char`
- Compound types: tuples, arrays, slices
- Type inference vs explicit annotation
- Type aliases with `type`
- Function syntax, early returns, diverging functions (`!`)

Mini-exercise: Write a temperature converter (C↔F) and a Fibonacci sequence generator.

### Module 2: Control Flow
**⏱ 1 day | 📁 `beginner/control_flow/`**

Topics:
- `if`/`else` as expressions
- `loop`, `while`, `for`
- Loop labels
- `break` with values
- `continue`
- `match` basics

### Module 3: Ownership System
**⏱ 3 days | 📁 `beginner/ownership/`** ⚠️ **CRITICAL**

Topics:
- Stack vs heap semantics
- Ownership rules: each value has exactly one owner
- Move semantics vs copy semantics
- The `Copy` trait
- `Clone` trait
- Borrowing: `&T` (shared reference) and `&mut T` (mutable reference)
- Rules of references
- Dangling references prevention
- The `Drop` trait
- `NLL` (Non-Lexical Lifetimes)

This is the most important module in the entire workspace. **Do not rush it.** Write every example by hand. Introduce deliberate bugs and read the compiler errors. Spend extra time here.

Mini-exercises:
- Implement a `BankAccount` that tracks ownership of funds
- Build a `StringBuilder` that demonstrates borrowing
- Create functions that accept different combinations of owned/mut/ref parameters

### Module 4: Structs, Enums, and Pattern Matching
**⏱ 3 days | 📁 `beginner/structs_enums/`**

Topics:
- Defining structs (named, tuple, unit)
- Struct update syntax
- Methods and associated functions (impl blocks)
- Enums and their variants
- `Option<T>` and `Result<T, E>`
- `if let` and `while let`
- Exhaustive matching
- Patterns: destructuring, guards, `@` bindings

Mini-exercises:
- Model a state machine with enums
- Implement `parse(&str) -> Option<i32>` that handles errors gracefully

### Assessment Checkpoint 1
At the end of Phase 1, you should be able to:
- Explain ownership, borrowing, and lifetimes in your own words
- Predict compiler errors for common ownership violations
- Implement recursive data structures using `Box`
- Write functions that accept and return references correctly
- Model domain concepts with structs and enums
- Use `match` and `if let` idiomatically

**Pass criteria:** Complete the beginner exercise suite with all tests passing:
```bash
cargo test -p beginner-exercises
```

---

## Phase 2: Building Abstractions (Week 3-5)

### Module 5: Error Handling
**⏱ 2 days | 📁 `intermediate/error_handling/`**

Topics:
- `Result<T, E>` deep dive
- `Option<T>` composition
- The `?` operator
- Custom error types with `thiserror`
- `anyhow` for application-level errors
- Error propagation patterns
- `panic!` vs `Result` — when to use which
- `unwrap()` and `expect()` — when acceptable

### Module 6: Traits and Generics
**⏱ 3 days | 📁 `intermediate/traits_generics/`**

Topics:
- Trait definition and implementation
- Default trait methods
- Generic functions and structs
- Trait bounds (`where` clauses)
- Associated types
- Generic lifetimes
- Trait objects (`dyn Trait`)
- Object safety
- The orphan rule
- Marker traits (`Sized`, `Send`, `Sync`, `Copy`, `Clone`)
- Derive macros
- Supertraits
- Fully qualified syntax

### Module 7: Closures and Iterators
**⏱ 2 days | 📁 `intermediate/closures_iterators/`**

Topics:
- Closure syntax: `|args| body`
- `Fn`, `FnMut`, `FnOnce` traits
- Capturing modes (by ref, by mut ref, by value)
- `move` closures
- Iterator trait and `IntoIterator`
- Iterator combinators: `map`, `filter`, `fold`, `flat_map`, `take`, `skip`
- Lazy evaluation
- Creating custom iterators
- Performance of iterator chains

### Module 8: Collections
**⏱ 2 days | 📁 `intermediate/collections/`**

Topics:
- `Vec<T>` — layout, capacity, growth strategy
- `HashMap<K, V>` — hashing, entry API
- `HashSet<T>`
- `BTreeMap` / `BTreeSet`
- `LinkedList` — when (not) to use
- `VecDeque`
- `BinaryHeap`
- String vs `&str` — when to use which
- Collection performance characteristics

### Module 9: Smart Pointers
**⏱ 2 days | 📁 `intermediate/smart_pointers/`**

Topics:
- `Box<T>` — heap allocation
- `Rc<T>` — reference counting
- `Arc<T>` — atomic reference counting
- `RefCell<T>` — interior mutability
- `Cell<T>` — copy types interior mutability
- `Mutex<T>` and `RwLock<T>`
- `Weak<T>` — preventing cycles
- Borrow rules at runtime vs compile time
- `Cow<T>` — clone-on-write

### Assessment Checkpoint 2
- Implement a generic binary search tree
- Write idiomatic error handling with custom errors
- Create a trait with associated types and implement it for multiple types
- Build a processing pipeline using iterator combinators
- Use `Rc<RefCell<T>>` for shared mutable state
- Explain when to use each smart pointer

---

## Phase 3: Systems Programming (Week 6-8)

### Module 10: Unsafe Rust
**⏱ 3 days | 📁 `advanced/unsafe_rust/`**

Topics:
- The `unsafe` keyword
- Raw pointers: `*const T` and `*mut T`
- Calling C functions via FFI
- Implementing `Send` and `Sync` manually
- Union types
- `#[repr(C)]`, `#[repr(packed)]`, `#[repr(align)]`
- `MaybeUninit<T>`
- `ManuallyDrop<T>`
- FFI safety: `extern "C"`, `#[no_mangle]`
- FFI with `cc` / `cmake` build scripts

### Module 11: Lifetimes (Deep Dive)
**⏱ 2 days | 📁 `advanced/lifetimes_deep/`**

Topics:
- Lifetime elision rules
- Multiple lifetime parameters
- Lifetime bounds: `T: 'a`
- `'static` lifetime
- Variance: covariance, invariance, contravariance
- Higher-ranked trait bounds (HRTB): `for<'a>`
- Subtyping and variance
- Lifetime coercion

### Module 12: Macros
**⏱ 2 days | 📁 `advanced/macros/`**

Topics:
- Declarative macros (`macro_rules!`)
- Repetition patterns: `$()*`, `$()+`, `$()?`
- Metavariable types: `expr`, `ty`, `ident`, `tt`, `block`, etc.
- Hygiene
- Procedural macros: derive, attribute, function-like
- `syn` and `quote` crates
- Writing custom `#[derive(...)]` macros

### Module 13: Async/Await
**⏱ 3 days | 📁 `advanced/async_await/`** *(see also `async_cookbook/`)*

Topics:
- Future trait
- `async fn` and `async { }` blocks
- `await` — what happens at suspension points
- Pin and Unpin
- Tokio runtime
- Tasks and spawning
- Channels: `mpsc`, `oneshot`, `broadcast`, `watch`
- Async I/O: `AsyncRead`/`AsyncWrite`
- Backpressure and buffering
- Cancellation safety

### Module 14: Concurrency
**⏱ 3 days | 📁 `advanced/concurrency/`** *(see also `concurrency_cookbook/`)*

Topics:
- `Send` and `Sync` traits
- `Mutex`, `RwLock`, `Barrier`, `Condvar`
- `AtomicBool`, `AtomicUsize`, `AtomicPtr`
- Memory ordering: `Relaxed`, `Acquire`, `Release`, `AcqRel`, `SeqCst`
- `crossbeam` crate — scoped threads, channels, sharded locks
- `rayon` crate — data parallelism
- Work stealing
- Lock-free data structures
- Deadlock prevention strategies

### Assessment Checkpoint 3
- Write an FFI binding to a small C library
- Implement a custom procedural derive macro
- Build an async HTTP client with proper error handling
- Implement a thread-safe concurrent data structure
- Use atomics with correct memory ordering

---

## Phase 4: Capstone Projects (Week 9-12)

### Project 1: CLI Grep Tool (1 week)
**📁 `projects/cli_grep/`**

Build a `grep` clone with:
- Recursive directory search
- Regex support (regex crate)
- Colorized output
- Context lines (before/after)
- Parallel file search with rayon
- `clap` CLI argument parsing

### Project 2: HTTP Server (1.5 weeks)
**📁 `projects/web_server/`**

Build a multi-threaded HTTP/1.1 server:
- TCP listener with `TcpListener`
- Thread pool
- Request parsing from scratch
- Response formatting
- Static file serving
- Concurrent connection handling

### Project 3: Key-Value Store (1.5 weeks)
**📁 `projects/key_value_store/`**

Build a persistent key-value store:
- `sled` or custom storage engine
- `tokio` async networking
- Custom protocol or HTTP API
- Thread-safe `HashMap`-like API
- Persistence with WAL (write-ahead log)
- Basic replication

### Project 4: Chat Server (1 week)
**📁 `projects/chat_server/`**

Build a WebSocket chat server:
- Room-based channels
- Broadcast with backpressure
- Graceful disconnection
- Rate limiting
- `tower` middleware

---

## Assessment Checkpoints

You'll find self-assessment files in each phase's exercise directory. Each checkpoint includes:

1. **Concept questions** — explain a concept in 2-3 sentences
2. **Code reading** — predict what a given Rust program does
3. **Error diagnosis** — given a compiler error, identify the bug
4. **Code writing** — implement a specified function or module
5. **Refactoring** — take working code and improve it

### Progress Tracking

```bash
# Track your progress through the workspace
phase=1  # Change as you progress
cargo test -p "phase${phase}-*" 2>&1 | grep "PASS\|FAIL\|test result"
```

---

## Interleaving Strategy

Learning is more effective when you interleave topics rather than studying them in isolation.

### Days 1-5 (First Week)
```diff
+ Morning (1hr):   New concepts from current module
+ Afternoon (1hr): Implement code examples
+ Evening (30min): Read compiler_notes/ on errors you encountered
+ Night (30min):   Do spaced repetition of previous modules
```

### After Week 1
```diff
+ Day 1: New theory
+ Day 2: Theory exercises
+ Day 3: Previous module's application
+ Day 4: New theory
+ Day 5: Mixed exercises from last 2 modules
+ Weekend: Review + glossary study
```

### During Project Phase
```diff
+ 60% Project implementation
+ 20% Reference lookup (patterns/, cookbooks/)
+ 20% Debugging and optimization
```

---

## When to Advance

You are ready to move to the next module when you can:

### Without looking at notes:
- [ ] Explain the concept to someone else (or to a rubber duck)
- [ ] Write code using the concept from scratch
- [ ] Predict what common compiler errors look like
- [ ] Answer "why would I use this" vs alternatives

### Speed benchmarks:
| Module | Can implement from scratch in |
|--------|-------------------------------|
| Variables | 5 min |
| Control flow | 5 min |
| Ownership basics | 15 min |
| Structs/Enums | 10 min |
| Pattern matching | 10 min |
| Error handling | 15 min |
| Traits/Generics | 20 min |
| Closures/Iterators | 15 min |
| Collections | 15 min |
| Smart pointers | 20 min |
| Unsafe Rust | 30 min |
| Macros | 30 min |
| Async | 45 min |
| Concurrency | 45 min |

These are guidelines, not strict rules. Some people internalize ownership in 2 days; others need 2 weeks. **Take the time you need.** The goal is deep understanding, not speed.

---

## Module Skipping Guide

If you have prior Rust experience, here's what you can skip:

### Skip entirely:
- `beginner/variables/` (if you've written 50+ lines of Rust)
- `beginner/control_flow/` (syntax is similar to C-like languages)

### Skim quickly (do exercises, skip reading):
- `beginner/ownership/` (if you're comfortable explaining move vs copy)
- `intermediate/error_handling/` (if you use `?` and `thiserror` regularly)
- `intermediate/collections/` (if you know performance characteristics)

### Do NOT skip (even for experienced devs):
- `advanced/unsafe_rust/` — unsafe is where Rust gets different
- `advanced/lifetimes_deep/` — variance and HRTBs are subtle
- `advanced/macros/` — procedural macros are unique to Rust
- `projects/*` — integration is where real learning happens

---

*Remember: Your goal is not to finish the workspace. Your goal is to internalize Rust's mental model. The workspace is your tool, not your taskmaster.*
