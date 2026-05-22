# Structs

**File: `src/main.rs`** | Run: `cargo run -p beginner-structs`

## Learning Objectives

- Define named-field structs, tuple structs, and unit structs
- Create and mutate struct instances
- Access and modify fields
- Implement methods with `impl` blocks
- Write associated functions (constructors)
- Use struct update syntax (`..`)
- Destructure structs
- Derive the `Debug` trait

## Types of Structs

### Named-Field Struct

```rust
struct User {
    name: String,
    age: u8,
    active: bool,
}
```

### Tuple Struct

```rust
struct Point(i32, i32, i32);
// Access: point.0, point.1, point.2
```

### Unit Struct

```rust
struct Unit;
// No fields. Used for marker traits or type-level programming.
```

## Methods vs Associated Functions

```rust
impl User {
    // Associated function (no self) — acts as constructor
    fn new(name: String) -> User { ... }

    // Method (immutable borrow)
    fn name(&self) -> &str { &self.name }

    // Method (mutable borrow)
    fn set_name(&mut self, name: String) { self.name = name; }

    // Method (takes ownership)
    fn consume(self) { ... }
}
```

## Struct Update Syntax

```rust
let user2 = User {
    name: String::from("Bob"),
    ..user1  // Fill remaining fields from user1 (moves non-Copy fields)
};
```

## Memory Layout (with padding)

```
struct User {
    name: String,  // 24 bytes (ptr + len + cap)
    age: u8,       // 1 byte
    active: bool,  // 1 byte
}
// Total: 32 bytes (with padding for alignment)
```

## Common Pitfalls

- ❌ Forgetting that struct update syntax moves non-Copy fields
- ❌ Trying to use a struct after it's been consumed by a method
- ❌ Forgetting to mark the entire instance as `mut` to mutate a field
- ❌ Implementing methods in the wrong `impl` block (multiple are fine)
- ✅ Use `#[derive(Debug)]` for easy printing of structs
- ✅ Use associated functions as constructors (`User::new(...)`)
