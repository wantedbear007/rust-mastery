# Beginner Rust: Fundamentals

> *"The foundation you build here determines the height you reach later."*

## Overview

This section covers the absolute fundamentals of Rust programming. Every concept taught here is essential for understanding everything that follows. Do not skip any module — each one builds on the previous.

## Modules

| Module | What You'll Learn |
|--------|------------------|
| **variables** | let, mut, const, shadowing, type inference, scoping |
| **ownership** | Ownership rules, move semantics, Clone, Copy, stack vs heap |
| **borrowing** | Shared (&T) and mutable (&mut T) references, NLL, rules |
| **slices** | &str, &[T], string slices, array slices, bounds |
| **strings** | String vs &str, UTF-8, manipulation, iteration |
| **vectors** | Vec<T>, push/pop, capacity, iteration, memory layout |
| **structs** | Named structs, tuple structs, unit structs, impl, methods |
| **enums** | Custom enums, Option, Result, combinators, memory layout |
| **pattern_matching** | match, if let, while let, destructuring, guards |
| **collections** | HashMap, HashSet, BTreeMap, VecDeque, Entry API |
| **modules** | mod, pub, use, module hierarchy, visibility |
| **error_handling** | Result, ?, thiserror, anyhow, custom errors |
| **exercises** | Hands-on practice problems with tests |

## Learning Path

1. **Start with variables** — understand how data is bound
2. **Study ownership thoroughly** — this is Rust's most unique feature
3. **Learn borrowing** — references are how you work *with* ownership
4. **Slices + Strings + Vectors** — the three essential collection types
5. **Structs + Enums** — building your own types
6. **Pattern matching** — the control flow that makes Rust expressive
7. **Collections** — standard library data structures
8. **Modules** — organizing your code
9. **Error handling** — writing robust programs
10. **Exercises** — test your understanding

## Running Modules

```bash
# Run any module
cargo run -p beginner-variables
cargo run -p beginner-ownership
cargo run -p beginner-exercises

# Run tests (exercises module)
cargo test -p beginner-exercises
```

## Key Takeaways

By the end of this section, you should:
- Understand ownership intuitively
- Read and write basic Rust programs
- Work with references without fighting the borrow checker
- Use enums and pattern matching naturally
- Handle errors idiomatically
- Organize code with modules

## Keywords

beginner, rust fundamentals, ownership, borrowing, references, slices, strings, vectors, structs, enums, pattern matching, collections, modules, error handling, variables, mutability, shadowing, Option, Result, move semantics, clone, copy, stack, heap

## Next Steps

After completing the beginner section, move to **intermediate/** where you'll learn traits, generics, lifetimes, and more advanced Rust concepts.
