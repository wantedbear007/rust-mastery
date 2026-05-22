# Slices

**File: `src/main.rs`** | Run: `cargo run -p beginner-slices`

## Learning Objectives

- Use string slices (`&str`) to view parts of a string
- Use array slices (`&[T]`) to view parts of an array
- Modify data through mutable slices (`&mut [T]`)
- Understand slice bounds and handle out-of-range safely
- Distinguish `String` from `&str`
- Slice strings properly at UTF-8 character boundaries
- Pass slices to functions (generic over ownership)

## Memory Layout

Slices are **fat pointers**: they store a pointer and a length, but **no capacity**.

```
String (owner):              &str (slice):
+--------+-------+-------+  +--------+-------+
|  ptr   | len:5 | cap:8 |  |  ptr   | len:5 |
+---|----+-------+-------+  +---|----+-------+
    |                           |
    v                           v
  +---------------------+     (same memory)
  | h | e | l | l | o |      no heap copy!
  +---------------------+
```

## Type Comparison

| Type          | Owned? | Heap? | Size             |
|---------------|--------|-------|------------------|
| `String`      | ✅     | ✅    | 24 bytes         |
| `&str`        | ❌     | ❌    | 16 bytes         |
| `Vec<T>`      | ✅     | ✅    | 24 bytes         |
| `&[T]`        | ❌     | ❌    | 16 bytes         |
| `[T; N]`      | ✅     | ❌    | `N * size_of<T>` |

## UTF-8 Safety

```rust
let s = "Здравствуйте"; // 12 chars, 24 bytes
&s[0..4];   // ✅ "Зд" (2 chars, 4 bytes)
&s[0..3];   // ❌ PANIC: not on char boundary
s.get(0..3); // ✅ Returns None safely
```

Always use `.get()` for bounds-safe slicing!

## Common Pitfalls

- ❌ Slicing a string at non-character boundaries (panics)
- ❌ Assuming slice indices are character indices
- ❌ Forgetting that slices are views, not owners
- ❌ Accessing out-of-bounds indices with `[]` instead of `.get()`
- ✅ Use `.get()` for safe bounds checking
