# Strings

**File: `src/main.rs`** | Run: `cargo run -p beginner-strings`

## Learning Objectives

- Distinguish `String` (owned, heap) from `&str` (borrowed)
- Create strings using `String::new`, `String::from`, `.to_string()`, `.to_owned()`
- Append content with `push` and `push_str`
- Concatenate strings with `+` operator and `format!`
- Understand why indexing is not allowed
- Iterate over characters and bytes
- Slice strings safely
- Use common string methods

## `String` vs `&str`

```
String layout (24 bytes):     &str layout (16 bytes):
+--------+------+------+     +--------+------+
| ptr    | len  | cap  |     | ptr    | len  |
+---|----+------+------+     +---|----+------+
    |                             |
    v                             v
  +--------+-----+             (same memory,
  | actual | data|              borrowed view)
  +--------+-----+
```

| Aspect          | `String`               | `&str`                    |
|-----------------|------------------------|---------------------------|
| Ownership       | Owned                  | Borrowed                  |
| Storage         | Heap                   | Anywhere (binary, heap)   |
| Mutable         | Yes (with `mut`)       | No                        |
| Growable        | Yes                    | No                        |
| Size on stack   | 24 bytes (ptr+len+cap) | 16 bytes (ptr+len)        |
| Best for        | Building/owning text   | Read-only, parameters     |

## UTF-8 Encoding

Rust strings are **valid UTF-8**. This means:

- A `char` is 4 bytes (Unicode scalar value)
- Characters in a string are 1–4 bytes each
- String indexing at byte `i` may fall in the middle of a char
- Always iterate with `.chars()` or use `.get(index)` for safe slicing

## Common Pitfalls

- ❌ Using `+` concatenation on the wrong side (moves LHS)
- ❌ Expecting O(1) indexing (Rust doesn't allow it)
- ❌ Slicing at non-character boundaries (panics)
- ❌ Passing `&String` to functions that should take `&str`
- ✅ Use `&str` for function parameters (more flexible)
- ✅ Prefer `format!` over many `+` concatenations
