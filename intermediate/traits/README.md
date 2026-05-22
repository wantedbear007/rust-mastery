# Rust Traits

**File:** `src/main.rs`

## What Are Traits?

Traits are Rust's way of defining **shared behavior** — similar to interfaces in
Java, protocols in Swift, or type classes in Haskell. They allow different types
to implement the same set of methods, enabling polymorphism without inheritance.

```rust
trait Speak {
    fn speak(&self) -> String;
}
```

Any type that implements `Speak` guarantees it has a `speak()` method.

---

## Concepts Demonstrated

| Concept | Code Location | Description |
|---|---|---|
| **Trait Definition** | `trait Speak { ... }` | Declaring method signatures |
| **Implementing Traits** | `impl Speak for Dog { ... }` | Adding trait behavior to a type |
| **Default Implementations** | `fn greet(&self) { ... }` | Methods with default bodies |
| **Trait Bounds** | `fn f<T: Speak>(...)` | Constraining generics |
| **`where` Clauses** | `fn f<T>(...) where T: Speak` | Cleaner bounds for complex cases |
| **Multiple Bounds** | `T: Speak + Debug` | Requiring multiple traits |
| **`impl Trait`** | `fn f() -> impl Speak` | Returning an opaque trait implementor |
| **Trait Objects** | `Box<dyn Speak>` | Dynamic dispatch via vtable |
| **Associated Types** | `trait Container { type Item; }` | Type placeholder in trait |
| **Supertraits** | `trait A: B { }` | Trait inheritance |
| **Derivable Traits** | `#[derive(Debug, Clone)]` | Auto-implemented traits |
| **Fully Qualified Syntax** | `<Type as Trait>::method()` | Disambiguating methods |
| **Orphan Rule** | Explained in comments | Coherence across crates |
| **Coherence** | Explained in comments | No overlapping impls |

---

## Generics vs Trait Objects

| Aspect | Generics (`T: Trait`) | Trait Objects (`dyn Trait`) |
|---|---|---|
| Dispatch | Static (monomorphized) | Dynamic (vtable lookup) |
| Performance | Faster, inlineable | Slight runtime overhead |
| Binary Size | Larger (duplicated code) | Smaller (single code path) |
| Heterogeneous | No (all same type) | Yes (Vec<Box<dyn Trait>>) |
| Object Safety | N/A | Traits must be object-safe |

---

## Associated Types vs Generic Traits

```rust
// Associated type — one impl per type
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

// Generic trait — multiple impls per type possible
trait Convert<T> {
    fn convert(&self) -> T;
}
```

Use **associated types** when the trait logically has one output type.
Use **generic traits** when you might want multiple implementations for the same type.

---

## The Orphan Rule

You can implement a trait for a type **only if** either:
- The trait is defined in your crate, OR
- The type is defined in your crate

This prevents two crates from both implementing `Display for Vec<T>`, which
would cause ambiguity.

---

## Fully Qualified Syntax

When multiple traits (or the inherent type) define the same method name,
disambiguate with:

```rust
<Type as TraitName>::method(&self, args...)
```

---

## Running

```bash
cargo run -p intermediate-traits
```
