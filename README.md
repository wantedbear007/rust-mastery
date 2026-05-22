# 🦀 Rust Mastery: From Fundamentals to Production Systems

> *"Rust is the language of the next decade of systems programming. This workspace is your forge."*

A comprehensive, hands-on learning repository designed to take you from a complete beginner to a proficient Rust engineer capable of building production-grade systems. This is not a tutorial — it's a **workspace** where theory meets practice through deliberate coding, real-world patterns, and deep systems understanding.

---

## Table of Contents

- [Learning Path Overview](#learning-path-overview)
- [Prerequisites](#prerequisites)
- [How to Use This Repository](#how-to-use-this-repository)
- [Workspace Structure](#workspace-structure)
- [Cargo Commands Cheat Sheet](#cargo-commands-cheat-sheet)
- [Setup Instructions](#setup-instructions)
- [Running Modules & Tests](#running-modules--tests)
- [Learning Philosophy](#learning-philosophy)
- [Recommended Learning Order](#recommended-learning-order)
- [Contribution Guide](#contribution-guide)
- [License](#license)

---

## Learning Path Overview

```
┌─────────────────────────────────────────────────────────────┐
│               RUST MASTERY LEARNING PATH                    │
├───────────┬──────────────┬──────────────┬───────────────────┤
│ BEGINNER  │ INTERMEDIATE │  ADVANCED    │    PROJECTS       │
├───────────┼──────────────┼──────────────┼───────────────────┤
│ Variables │ Error Handling│ Unsafe Rust  │ CLI Tools         │
│ Ownership │ Traits       │ FFI          │ Web Servers       │
│ Borrowing │ Generics     │ Macros       │ Databases         │
│ Lifetimes │ Closures     │ Allocators   │ Networking        │
│ Structs   │ Iterators    │ Assembly     │ Embedded          │
│ Enums     │ Collections  │ Compiler     │ Compilers         │
│ Matching  │ Smart Ptrs   │ Optimization │ Game Engines      │
│ Modules   │ Concurrency  │ Kernel Dev   │ WASM              │
│ Error     │ Async        │             │                   │
│ Handling  │ Testing      │             │                   │
│ I/O       │             │             │                   │
└───────────┴──────────────┴──────────────┴───────────────────┘
```

---

## Prerequisites

- **Programming experience** in at least one language (C, C++, Python, Java, or similar)
- **Basic terminal proficiency**: navigating directories, running commands, using a text editor
- **Git** installed and configured
- **A code editor** (VS Code recommended with rust-analyzer extension)
- **Curiosity** about how computers work at a lower level

No prior Rust knowledge is required. If you're new to systems programming, start with the beginner modules and take your time with ownership and borrowing — they're unique to Rust and take repetition to internalize.

---

## How to Use This Repository

1. **Clone the repository and explore the workspace structure.**
2. **Read the relevant guide** in `docs/learning_path.md` before diving into modules.
3. **Work through the modules in order** — each builds on the previous.
4. **Run every code example.** Reading Rust code is not the same as writing it.
5. **Do the exercises.** The exercises directory contains tests that verify your understanding.
6. **Break things deliberately** — change code, introduce bugs, and read the compiler errors.
7. **Use the companion guides** (`compiler_notes/`, `memory_model/`, etc.) as reference when stuck.
8. **Build the final projects** — they integrate everything you've learned.

---

## Workspace Structure

```
rust-mastery/
├── README.md                     # This file
├── Cargo.toml                    # Workspace manifest
│
├── docs/                         # Learning guides
│   └── learning_path.md          # Detailed module sequencing
│
├── beginner/                     # Beginner modules (2-3 weeks)
│   ├── variables/
│   ├── ownership/
│   ├── control_flow/
│   ├── structs_enums/
│   ├── pattern_matching/
│   └── exercises/
│
├── intermediate/                 # Intermediate modules (3-4 weeks)
│   ├── error_handling/
│   ├── traits_generics/
│   ├── closures_iterators/
│   ├── collections/
│   ├── smart_pointers/
│   └── exercises/
│
├── advanced/                     # Advanced modules (4-6 weeks)
│   ├── unsafe_rust/
│   ├── lifetimes_deep/
│   ├── macros/
│   ├── async_await/
│   ├── concurrency/
│   └── exercises/
│
├── projects/                     # Capstone projects
│   ├── cli_grep/
│   ├── web_server/
│   ├── key_value_store/
│   └── chat_server/
│
├── reference/                    # Deep-dive reference materials
│   ├── compiler_notes/           # Understanding rustc
│   ├── memory_model/             # Stack, heap, layout
│   ├── ecosystem_map/            # Crate comparisons
│   ├── debugging_cookbook/       # Debugging recipes
│   ├── performance_cookbook/     # Optimization recipes
│   ├── async_cookbook/           # Async patterns
│   ├── concurrency_cookbook/     # Concurrency patterns
│   ├── patterns/                 # Design patterns
│   ├── anti_patterns/            # Anti-patterns to avoid
│   └── glossary/                 # Comprehensive term glossary
│
└── solutions/                    # Exercise solutions (check sparingly)
    └── ...
```

---

## Cargo Commands Cheat Sheet

| Command | Description |
|---------|-------------|
| `cargo new <name>` | Create a new binary crate |
| `cargo new <name> --lib` | Create a new library crate |
| `cargo build` | Compile debug build |
| `cargo build --release` | Compile with optimizations |
| `cargo run` | Build and run |
| `cargo run -p <package>` | Run a specific workspace member |
| `cargo test` | Run all tests |
| `cargo test -p <package>` | Test a specific workspace member |
| `cargo test <test_name>` | Run a specific test by name |
| `cargo check` | Check code for errors without producing binary |
| `cargo fmt` | Auto-format code |
| `cargo clippy` | Run lints and suggestions |
| `cargo doc --open` | Build and open documentation |
| `cargo add <crate>` | Add a dependency |
| `cargo remove <crate>` | Remove a dependency |
| `cargo tree` | Display dependency tree |
| `cargo udeps` | Find unused dependencies (needs `cargo-udeps`) |
| `cargo audit` | Check for security vulnerabilities |
| `cargo expand` | Expand macros (needs `cargo-expand`) |
| `cargo build --target <target>` | Cross-compile for a target |
| `RUST_BACKTRACE=1 cargo run` | Run with full backtrace |
| `RUST_LOG=debug cargo run` | Run with debug logging |

---

## Setup Instructions

### 1. Install Rust

```bash
# Install rustup (Rust toolchain manager)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Follow the on-screen instructions, then restart your shell or run:
source "$HOME/.cargo/env"

# Verify installation
rustc --version   # e.g., rustc 1.85.0
cargo --version   # e.g., cargo 1.85.0
rustup --version  # e.g., rustup 1.28.0
```

### 2. Configure Your Toolchain

```bash
# Install the latest stable toolchain
rustup install stable

# Set stable as default
rustup default stable

# Install nightly (for some advanced features)
rustup install nightly

# Install Rust source code (for rustc --explain and standard library docs)
rustup component add rust-src

# Install rust-analyzer for IDE support
rustup component add rust-analyzer
```

### 3. Install Useful Tools

```bash
# Formatter and linter
rustup component add rustfmt
rustup component add clippy

# Cargo subcommands
cargo install cargo-edit      # add/remove/upgrade deps
cargo install cargo-watch     # auto-rebuild on changes
cargo install cargo-expand    # expand macros
cargo install cargo-udeps     # find unused dependencies
cargo install cargo-audit     # security audit
cargo install cargo-criterion # better benchmarking
cargo install flamegraph      # CPU profiling
```

### 4. VS Code Configuration

Install the **rust-analyzer** extension. Recommended `settings.json`:

```jsonc
{
  "rust-analyzer.check.command": "clippy",
  "rust-analyzer.checkOnSave": true,
  "rust-analyzer.inlayHints.typeHints.enable": true,
  "rust-analyzer.inlayHints.parameterHints.enable": true,
  "rust-analyzer.linkedProjects": ["./Cargo.toml"],
  "editor.formatOnSave": true,
  "rust-analyzer.rustfmt.extraArgs": ["+nightly"],
  "[rust]": {
    "editor.defaultFormatter": "rust-lang.rust-analyzer"
  }
}
```

### 5. Verify Everything Works

```bash
cd rust-mastery
cargo check
```

If you see no errors, your environment is ready.

---

## Running Modules & Tests

Each module is a separate Cargo package within the workspace. Run them individually:

```bash
# Run a specific module's binary
cargo run -p beginner-variables

# Run tests for a specific module
cargo test -p beginner-exercises

# Run tests across the entire workspace
cargo test --workspace

# Compile a module without running
cargo build -p intermediate-traits

# Watch a module and auto-recompile on changes
cargo watch -x "run -p beginner-variables"
```

---

## Learning Philosophy

This workspace is built on four core principles:

### 1. Deliberate Practice
You learn Rust by **writing Rust**, not reading about it. Every guide is paired with exercises. The ratio is roughly 20% reading, 80% coding.

### 2. Compiler as Teacher
Rust's compiler gives some of the best error messages in the industry. This workspace teaches you to read, understand, and appreciate compiler output. When you get an error, the goal is not just to fix it — it's to understand **why** the compiler rejected your code.

### 3. Systems Thinking
Rust is a systems language. Understanding ownership, borrowing, and lifetimes means understanding how memory works. This workspace connects Rust's rules to the underlying hardware model — the stack, the heap, CPU caches, and the allocator.

### 4. Real-World Patterns
By the end, you won't just know Rust syntax — you'll know how to structure production applications. The advanced modules cover error handling strategies, architectural patterns, testing methodologies, and performance optimization.

---

## Recommended Learning Order

| Phase | Modules | Outcome |
|-------|---------|---------|
| **Week 1-2** | Variables, Control Flow, Ownership, Structs & Enums, Pattern Matching | Write basic Rust programs, understand ownership |
| **Week 3-4** | Error Handling, Traits & Generics, Closures, Collections, Smart Pointers | Build reusable abstractions, handle errors idiomatically |
| **Week 5-6** | Unsafe Rust, Lifetime Deep Dive, Macros, Async, Concurrency | Write safe unsafe code, build concurrent systems |
| **Week 7-8** | Capstone Projects | Portfolio-ready Rust applications |

See [`docs/learning_path.md`](docs/learning_path.md) for a day-by-day breakdown.

---

## Contribution Guide

Contributions are welcome! Here's how:

1. **Fork the repository** and create a feature branch
2. **Follow the existing structure** — match naming conventions and directory layout
3. **Include tests** for any new exercises or modules
4. **Run `cargo clippy` and `cargo fmt`** before submitting
5. **Keep explanations clear** — write for someone learning Rust, not an expert
6. **Add yourself to the contributors list** in your PR

Types of contributions we love:
- 🐛 Fixing bugs in examples or exercise tests
- 📝 Improving explanations or adding missing details
- ✨ Adding new exercises or mini-projects
- 🌐 Translating guides into other languages
- 📊 Adding benchmark comparisons or performance notes

---

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.

---

*Built with ❤️ for the Rust community. Remember: the compiler is your friend, not your enemy.*
