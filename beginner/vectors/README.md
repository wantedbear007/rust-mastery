# Vectors

**File: `src/main.rs`** | Run: `cargo run -p beginner-vectors`

## Learning Objectives

- Create vectors with `Vec::new`, `vec![]`, and `Vec::with_capacity`
- Add and remove elements with `push`, `pop`, `insert`, `remove`
- Access elements safely with `[]`, `.get()`, `.first()`, `.last()`
- Iterate using `for`, `.iter()`, `.iter_mut()`, `.into_iter()`
- Understand capacity and reallocation
- Use common operations: `sort`, `reverse`, `dedup`, `retain`, `drain`
- Distinguish `Vec<T>` from arrays `[T; N]`

## Memory Layout

```
let v = vec![1, 2, 3, 4];

Stack (24 bytes):         Heap:
+--------+------+------+ +------------------+
| ptr    | len  | cap  | | 1 | 2 | 3 | 4 |
+---|----+------+------+ +------------------+
    |
    └──► heap buffer
```

## Growth Strategy

When a `Vec` runs out of capacity, it allocates a new buffer (typically 2× the old size) and moves all elements:

```
Capacity: 4 → push(5) → Capacity: 8
[1, 2, 3, 4]         [1, 2, 3, 4, 5, _, _, _]
↑ old buffer freed    ↑ new buffer (double size)
```

## Vec vs Array

| Feature        | `Vec<T>`              | `[T; N]`              |
|----------------|-----------------------|-----------------------|
| Size           | Dynamic (heap)        | Fixed (stack)         |
| Growable       | Yes                   | No                    |
| Copy semantics | No (moved)            | Yes (if T: Copy)      |
| Performance    | Slightly slower       | Fastest               |
| When to use    | Unknown/var. size     | Known, small, fixed   |

## Common Pitfalls

- ❌ Indexing out of bounds with `[]` (panics)
- ❌ Forgetting `.into_iter()` consumes the vector
- ❌ Unnecessary reallocation (use `with_capacity` if you know the size)
- ❌ Using `insert(0, ...)` repeatedly (O(n) each time—use VecDeque instead)
- ✅ Use `Vec::with_capacity(n)` when you know approximate size
