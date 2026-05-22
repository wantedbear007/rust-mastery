# Pattern Matching

**File: `src/main.rs`** | Run: `cargo run -p beginner-pattern-matching`

## Learning Objectives

- Use `match` for exhaustive pattern matching
- Match literals, multiple patterns (`|`), and ranges (`..=`)
- Destructure structs, enums, and tuples
- Add guard clauses with `if`
- Use `@` bindings to match and capture
- Use `if let` for single-pattern convenience
- Use `while let` for loop-with-pattern
- Use `let else` for destructure-or-return
- Understand match ergonomics

## Pattern Types

| Pattern         | Example                | Matches                         |
|-----------------|------------------------|---------------------------------|
| Literal         | `1`                    | The value 1                     |
| Wildcard        | `_`                    | Anything (ignored)              |
| Multiple        | `1 | 2 | 3`           | 1, 2, or 3                      |
| Range           | `1..=5`                | 1 through 5 (inclusive)         |
| Struct          | `Point { x, y }`      | Destructures a struct           |
| Tuple           | `(a, b, c)`           | Destructures a tuple            |
| Guard           | `n if n > 0`          | Adds a condition                |
| @ binding       | `n @ 1..=5`           | Matches range AND binds value   |
| Enum            | `Some(x)`             | Matches enum variant with data  |

## Match Exhaustiveness

`match` must cover **all** possible values:

```rust
match x {
    1 => println!("one"),
    2 => println!("two"),
    _ => println!("everything else"),  // wildcard needed!
}
```

## if let / while let / let else

```rust
// if let: convenient for one pattern
if let Some(x) = optional { ... }

// while let: loop while pattern matches
while let Some(x) = iterator.next() { ... }

// let else: destructure or return
let Ok(val) = result else { return; };
```

## Common Pitfalls

- ❌ Forgetting the wildcard `_` in non-exhaustive matches
- ❌ Using `if let` when `match` would be clearer (multiple arms)
- ❌ Confusing `=` (assignment) with `=>` (match arm)
- ❌ Not realizing that match arms are expressions (they can return values)
- ✅ Prefer `match` for 2+ cases, `if let` for 1 case, `let else` for fallible destructuring
