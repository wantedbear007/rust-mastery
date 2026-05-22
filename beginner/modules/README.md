# Modules

**Files: `src/lib.rs`, `src/main.rs`, `src/greetings.rs`, `src/math/mod.rs`, `src/math/operations.rs`** | Run: `cargo run -p beginner-modules`

## Learning Objectives

- Organize code into modules with `mod`
- Control visibility with `pub`, `pub(crate)`, and private (default)
- Import items with `use` and rename with `as`
- Use nested import paths
- Create inline modules and file-based modules
- Re-export items with `pub use`

## Module Tree

```
src/lib.rs (crate root)
├── greetings (src/greetings.rs)
│   ├── hello()              [pub]
│   ├── goodbye()            [pub(crate)]
│   └── internal_greeting()  [private]
├── math (src/math/mod.rs)
│   ├── add()                [pub]
│   ├── subtract()           [pub]
│   ├── helper               [pub(super)]
│   └── operations (src/math/operations.rs)
│       ├── divide()         [pub]
│       └── modulo()         [pub]
└── utils (inline in lib.rs)
    ├── print_result()       [pub]
    └── internal_utils()     [private]
```

## Visibility Levels

| Level          | Accessible from               |
|----------------|-------------------------------|
| Private        | Current module only           |
| `pub(super)`   | Parent module only            |
| `pub(crate)`   | Anywhere in the crate         |
| `pub`          | Anywhere (external too)       |

## Import Patterns

```rust
// Single import
use crate::math::add;

// Nested import
use math::{add, subtract};

// Renaming
use math::operations as ops;

// Re-export
pub use greetings::hello;
```

## Module File Layout

```
src/
├── lib.rs          → declares modules
├── main.rs         → binary entry point
├── greetings.rs    → `mod greetings;`
└── math/
    ├── mod.rs      → `mod math;`
    └── operations.rs → `mod operations;`
```

## Common Pitfalls

- ❌ Forgetting `pub` on items you want to expose
- ❌ Circular module dependencies
- ❌ Not having a `mod.rs` or using the wrong file naming
- ❌ Confusing `use crate::` (absolute path) with `use self::` (relative path)
- ✅ Prefer `pub(crate)` over `pub` when items are internal to your crate
