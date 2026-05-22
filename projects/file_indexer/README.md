# File Indexer

A file system indexing and search tool that recursively walks directories, computes file hashes, stores metadata, and watches for file system changes. This project teaches systems-level file I/O, directory traversal, and event-driven programming in Rust.

## Overview

This project builds a file indexing engine that scans directory trees, computes SHA-256 hashes of file contents, stores metadata (size, modification time, permissions) in a searchable index, and uses the `notify` crate to watch for real-time file system changes. It demonstrates how to work with the filesystem API in Rust, handle large directory trees efficiently, implement incremental updates, and provide search capabilities over indexed metadata.

## Architecture

```
src/
├── main.rs      — CLI entry point, scan orchestration, change watcher, search logic
```

**Planned module structure** (as the project requires implementation):
- `indexer.rs` — Directory traversal, file hashing, metadata extraction
- `store.rs` — Index persistence using JSON or SQLite
- `watcher.rs` — File system event monitoring with `notify`
- `search.rs` — Query parsing and matching against indexed files
- `types.rs` — FileEntry, Index, SearchQuery struct definitions

**Indexing Pipeline**:
1. CLI receives a directory path to index
2. `walkdir` (or recursive `std::fs::read_dir`) traverses all subdirectories
3. For each file, compute SHA-256 hash, extract metadata (size, modified, permissions)
4. Bundle into a `FileEntry` struct, store in the index
5. Index is serialized and persisted to disk
6. File watcher is started to detect creates, modifies, deletes
7. On change events, the index is incrementally updated

## How to Run

```bash
# Index a directory
cargo run -p file-indexer -- index /path/to/directory

# Search the index
cargo run -p file-indexer -- search "query"

# Watch a directory for changes
cargo run -p file-indexer -- watch /path/to/directory

# Show index statistics
cargo run -p file-indexer -- stats
```

## API Documentation

### CLI Commands

| Command   | Arguments              | Description                           |
|-----------|------------------------|---------------------------------------|
| `index`   | `<path>`               | Recursively index a directory         |
| `search`  | `<query>` `[--filter by:ext]` | Search indexed files by name/path |
| `watch`   | `<path>`               | Watch directory for real-time changes |
| `stats`   |                        | Show index statistics                 |
| `update`  | `<path>`               | Incrementally update an existing index |

### FileEntry Struct Fields

| Field        | Type                  | Description                        |
|--------------|-----------------------|------------------------------------|
| `path`       | `PathBuf`             | Absolute path to the file          |
| `size`       | `u64`                 | File size in bytes                 |
| `hash`       | `String`              | SHA-256 hex digest of file content |
| `modified`   | `DateTime<Utc>`       | Last modification timestamp        |
| `created`    | `DateTime<Utc>`       | File creation timestamp            |
| `permissions` | `String`             | Unix-style permission string       |
| `is_dir`     | `bool`                | Whether the entry is a directory   |
| `extension`  | `Option<String>`      | File extension                     |

## File Structure

```
file_indexer/
├── Cargo.toml    — Serde, serde_json, chrono, uuid, notify, anyhow
└── src/
    └── main.rs   — Indexing logic, CLI parsing, file walking, change watching, search
```

## Key Rust Concepts Demonstrated

- **File System API**: `std::fs` for reading directories, file metadata, and file content
- **Directory Traversal**: Recursive directory walking with `std::fs::read_dir` and enter/leave patterns
- **Cryptographic Hashing**: SHA-256 computation of file contents for deduplication detection
- **File Metadata**: Extracting `std::fs::Metadata` for size, modified time, permissions, file type
- **File System Watching**: Using `notify` crate for real-time change events
- **Event-Driven Programming**: Reacting to create/modify/delete events with index updates
- **Serialization**: Persisting index data with serde_json for fast startup
- **Path Handling**: `PathBuf` and `Path` APIs for cross-platform path manipulation
- **Error Handling**: Propagating I/O errors with `anyhow::Context`
- **CLI Argument Parsing**: Command-based CLI with subcommands for index/search/watch
- **Performance Considerations**: Skipping hidden files, following symlinks (optionally)
- **Progress Reporting**: Showing scan progress for large directory trees

## Learning Outcomes

After completing this project, you will be able to:
- Recursively traverse directory trees using Rust's filesystem API
- Compute file hashes for content-based identification
- Extract and work with file metadata (size, permissions, timestamps)
- Implement file system change monitoring with the `notify` crate
- Build a searchable index of file metadata
- Serialize and persist complex data structures to disk
- Handle large file trees efficiently with streaming processing
- Implement incremental index updates from file system events

## Extension Ideas

- Add full-text search within file contents
- Implement a daemon mode that runs continuously in the background
- Add content-based duplicate file detection using hashes
- Support multiple index profiles for different directories
- Add a TUI or web interface for browsing the index
- Implement file tagging and custom metadata
- Add regex-based search patterns
- Generate reports (largest files, oldest files, file type distribution)
- Support network drives and symlink handling options

## Troubleshooting

| Problem                          | Solution                                               |
|----------------------------------|--------------------------------------------------------|
| Permission denied on files       | Run with elevated permissions or skip protected files  |
| Out of memory on large trees     | Use streaming iteration instead of collecting all at once |
| notify crate fails to watch      | Check OS limits for file watchers (`fs.inotify.max_user_watches`) |
| Index file grows too large       | Consider using SQLite instead of JSON for storage      |
| Hash computation is slow         | Skip large files or use a faster hash algorithm        |
| symlink loops                    | Implement visited-path tracking to detect cycles       |

## Keywords

file system, directory traversal, indexing, SHA-256, hashing, metadata, file watcher, notify, search, filesystem events, path handling, walk directory, recursive scan, deduplication, file metadata, inode, permissions

## Related Modules

Complete these before starting this project:
- **beginner/structs** — Struct definitions for FileEntry and Index
- **beginner/error_handling** — I/O error handling patterns
- **intermediate/serialization** — Serde for index persistence
- **intermediate/iterators** — Iterator chains for file filtering and transformation
- **projects/cli_todo_app** — CLI structure with subcommands
