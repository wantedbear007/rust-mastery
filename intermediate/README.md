# Intermediate Rust: Type System & Advanced Abstractions

> *"Moving beyond syntax — understanding Rust's type system and zero-cost abstractions."*

## Overview

This section bridges the gap between writing Rust and *understanding* Rust at a deeper level. You'll explore traits, generics, lifetimes, smart pointers, and the type system features that make Rust powerful.

## Modules

| Module | What You'll Learn |
|--------|------------------|
| **traits** | Defining/implementing traits, bounds, where clauses, trait objects, associated types |
| **generics** | Generic types/functions, monomorphization, const generics, turbofish |
| **lifetimes** | Lifetime annotations, elision rules, struct lifetimes, 'static, variance |
| **smart_pointers** | Box, Rc, Arc, Cell, RefCell, Mutex, Deref, Drop, interior mutability |
| **iterators** | Iterator trait, adapters, consumers, custom iterators, lazy evaluation |
| **closures** | Fn/FnMut/FnOnce, capture modes, closures as arguments, move semantics |
| **testing** | Unit/integration/doc tests, test organization, property-based testing |
| **macros** | macro_rules!, captures, repetition, hygiene, common patterns |
| **unsafe_rust** | Raw pointers, unsafe blocks, invariants, soundness |
| **ffi_intro** | extern blocks, C interop, ABI, build.rs, linking |
| **exercises** | Practice problems with tests |

## Learning Path

1. **Traits + Generics** — Rust's abstraction toolkit (study these together)
2. **Lifetimes** — the hardest concept; take your time
3. **Smart pointers** — ownership patterns beyond simple references
4. **Iterators + Closures** — functional Rust (study together)
5. **Testing** — make your code reliable
6. **Macros** — metaprogramming
7. **Unsafe + FFI** — interfacing with the system

## Running Modules

```bash
cargo run -p intermediate-traits
cargo run -p intermediate-lifetimes
cargo test -p intermediate-testing
cargo test -p intermediate-exercises
```

## Key Takeaways

By the end of this section, you should:
- Design with traits and generics naturally
- Understand lifetime annotations without confusion
- Choose the right smart pointer for any situation
- Write iterator chains and closures fluently
- Test your code comprehensively
- Understand unsafe and when it's justified
- Read most Rust code in the wild

## Prerequisites

Complete **beginner/** before starting this section.

## Keywords

intermediate, traits, generics, lifetimes, smart pointers, Box, Rc, Arc, RefCell, interior mutability, iterators, closures, testing, macros, unsafe, FFI, type system, zero-cost abstractions, monomorphization, trait objects, dyn, impl trait

## Next Steps

After completing intermediate, move to **advanced/** where you'll learn async, concurrency, networking, and systems programming.
