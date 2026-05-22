# Borrowing and References

**File: `src/main.rs`** | Run: `cargo run -p beginner-borrowing`

## Learning Objectives

- Understand shared references (`&T`) for read-only access
- Use mutable references (`&mut T`) for exclusive write access
- Memorize the borrowing rules: one `&mut T` **XOR** many `&T`
- Understand NLL (Non-Lexical Lifetimes)
- Recognize dangling references and how the compiler prevents them
- Use references in function parameters

## The Borrowing Rules

1. **At any time, you can have either:**
   - One mutable reference, **or**
   - Any number of immutable references.
2. **References must always be valid** (no dangling pointers).

## Reference Diagram

```
owner: String
+-----------+----------+----------+
|  ptr      |  len     |  cap     |
+----|------+----------+----------+
     |
     v
+-----------------------------+
| 'H' | 'e' | 'l' | 'l' | 'o' |  (heap)
+-----------------------------+
     ^
     |
&s (shared ref): [ptr to s's ptr area]

&mut s (mut ref): [ptr to s's ptr area]  (exclusive)
```

## Comparison: &T vs &mut T

| Feature            | `&T` (shared)     | `&mut T` (mutable) |
|--------------------|-------------------|-------------------|
| Read access        | ✅ Yes            | ✅ Yes            |
| Write access       | ❌ No             | ✅ Yes            |
| Number allowed     | Unlimited         | Exactly one       |
| Coexist with other | ✅ Yes (with &T)  | ❌ No             |

## NLL (Non-Lexical Lifetimes)

The borrow checker tracks the **last use** of a reference, not the end of the scope:

```rust
let mut s = String::from("hi");
let r = &s;
println!("{r}");           // last use of r
s.push_str(" there");      // ✅ OK: r's borrow ended
```

## Common Pitfalls

- ❌ Trying to mutate through a shared reference
- ❌ Creating a mutable reference while immutable references exist
- ❌ Returning a reference to a local variable (dangling reference)
- ❌ Using the owner while it's borrowed
- ✅ References are non-owning; the borrower doesn't free the data
