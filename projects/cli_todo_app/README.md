# CLI TODO App

A command-line TODO application with JSON file persistence, UUID-based identification, and full CRUD operations. This is the first project in the Rust Mastery series and acts as a bridge between learning Rust basics and building real-world applications.

## Overview

This project teaches practical Rust application development by building a fully functional TODO list manager that runs entirely in the terminal. It uses `clap` for argument parsing, `serde`/`serde_json` for data serialization, and `uuid`/`chrono` for identity and timestamps. Todo items are persisted to a JSON file and can be managed entirely from the command line. The project emphasizes clean module separation, error handling with `anyhow`, and idiomatic Rust patterns for real-world CLI tools.

## Architecture

```
src/
├── main.rs      — Entry point, CLI parsing with clap derive macros, command dispatch
├── todo.rs      — Todo and TodoManager structs with full CRUD operations
└── storage.rs   — JSON file read/write persistence layer
```

**Data Flow**: The user invokes a CLI command → `main.rs` parses arguments via `clap` → dispatches to the appropriate action → `TodoManager` methods operate on the in-memory `Vec<Todo>` → changes are persisted by `Storage` to a JSON file.

**Todo Struct**: A single item with `id` (UUIDv4), `title`, `description`, `completed` boolean, `created_at` timestamp, and optional `completed_at` timestamp. The struct derives `Serialize` and `Deserialize` for JSON round-tripping.

**TodoManager**: Owns a `Vec<Todo>` and provides `add()`, `list()`, `complete()`, `delete()`, and `get()` methods. The `list()` method supports filtering to show only pending items via a boolean flag.

**Storage**: Reads the `TodoManager` from a JSON file on load and writes it back on save. Uses `anyhow::Context` for descriptive error messages if file I/O or deserialization fails. If the file does not exist on load, an empty `TodoManager` is returned.

## How to Run

```bash
cargo run -p cli-todo-app -- add "Buy groceries" -d "Milk, eggs, bread"
cargo run -p cli-todo-app -- list
cargo run -p cli-todo-app -- list --pending
cargo run -p cli-todo-app -- complete <uuid>
cargo run -p cli-todo-app -- delete <uuid>
cargo run -p cli-todo-app -- show <uuid>
```

Use `-f <path>` to specify a custom storage file (default: `todos.json`):
```bash
cargo run -p cli-todo-app -- -f my_todos.json add "Task"
```

## API Documentation

### CLI Commands

| Command    | Arguments                     | Description                        |
|------------|-------------------------------|------------------------------------|
| `add`      | `<title>` `[-d <description>]` | Add a new todo item                |
| `list`     | `[-p --pending]`              | List all (or pending only) todos   |
| `complete` | `<id>`                        | Mark a todo as completed           |
| `delete`   | `<id>`                        | Remove a todo                      |
| `show`     | `<id>`                        | Show full details of a todo        |

### Todo Struct Fields

| Field          | Type                  | Description                           |
|----------------|-----------------------|---------------------------------------|
| `id`           | `Uuid`                | Unique identifier (UUIDv4)            |
| `title`        | `String`              | Short task title                      |
| `description`  | `String`              | Longer description (may be empty)     |
| `completed`    | `bool`                | Completion status                     |
| `created_at`   | `DateTime<Utc>`       | Creation timestamp                    |
| `completed_at` | `Option<DateTime<Utc>>` | Completion timestamp (None if pending) |

## File Structure

```
cli_todo_app/
├── Cargo.toml    — Package definition with workspace dependencies
└── src/
    ├── main.rs   — CLI entry point, clap parser, command dispatch logic
    ├── todo.rs   — Todo and TodoManager data model with methods
    └── storage.rs — File-based persistence using serde_json
```

## Key Rust Concepts Demonstrated

- **Derive Macros**: `#[derive(Parser, Subcommand)]` from clap, `#[derive(Serialize, Deserialize)]` from serde
- **Result-based Error Handling**: Using `anyhow::Result` and `anyhow::Context` for idiomatic error propagation
- **Module System**: Splitting code across `main.rs`, `todo.rs`, and `storage.rs` with `mod` declarations
- **File I/O**: `std::fs::read_to_string` and `std::fs::write` for persistence
- **Serde Serialization**: Round-tripping Rust structs to/from JSON with pretty-printing
- **UUID Generation**: Creating unique identifiers with `uuid::Uuid::new_v4()`
- **DateTime Handling**: Using `chrono::Utc::now()` for timestamps
- **Ownership and Borrowing**: Iterator patterns with `iter()`, `iter_mut()`, and `find()` on Vec
- **Pattern Matching**: Match on the `Commands` enum for dispatch
- **Generic Types**: Using `Option<DateTime<Utc>>` for nullable fields

## Learning Outcomes

After completing this project, you will be able to:
- Structure a Rust project into multiple modules with clear responsibilities
- Use `clap` derive macros to build type-safe CLI argument parsers
- Serialize and deserialize data with `serde` and `serde_json`
- Handle file I/O errors idiomatically with `anyhow`
- Work with UUIDs and DateTime types
- Implement CRUD operations on collections
- Use `cargo run` with workspace package selection

## Extension Ideas

- Add categories/tags for todos with filtering
- Implement due dates with sorting and overdue highlighting
- Add priority levels (low, medium, high)
- Support editing existing todos (update title/description)
- Add search by keyword across titles and descriptions
- Implement data export to CSV or Markdown
- Add colorized terminal output with `colored` or `termion` crate
- Add undo/redo functionality with a command history stack

## Troubleshooting

| Problem                          | Solution                                                   |
|----------------------------------|------------------------------------------------------------|
| `command not found: cargo`       | Install Rust via https://rustup.rs                         |
| `error[E0463]: can't find crate` | Run `cargo build` in the workspace root to fetch deps      |
| JSON file corrupt                | Delete `todos.json` to start fresh, or fix manually        |
| UUID parse error                 | Copy the full UUID from `list` output (including dashes)   |
| Workspace build errors           | Ensure you're running from the workspace root directory    |

## Keywords

CLI, clap, serde, serde_json, todo, CRUD, command-line, JSON persistence, UUID, chrono, anyhow, derive macros, file I/O, Result handling, workspace member

## Related Modules

Complete these before starting this project:
- **beginner/structs** — Understanding struct definitions and impl blocks
- **beginner/enums** — Enum pattern matching for command dispatch
- **beginner/error_handling** — Result, unwrap, and the `?` operator
- **beginner/modules** — Organizing code with the module system
- **intermediate/serialization** — serde derive macros and JSON handling
