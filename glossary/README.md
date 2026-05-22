# Rust Glossary

> *"A shared vocabulary is the foundation of clear thinking. Know the terms, know the language."*

A comprehensive reference of Rust terminology, each entry with a definition, explanation, code example, common mistakes, and related terms.

---

## How to Use This Glossary

- Terms are listed alphabetically
- Each entry includes a **one-line definition**, **detailed explanation** with code, **common mistakes**, and **related terms**
- If you encounter an unfamiliar term while working through the workspace, look it up here
- Use this for spaced repetition: cover the definition and try to recall it

---

## A

### Aliasing
> The existence of multiple references to the same memory location.

Rust's borrow checker enforces that aliasing and mutation are mutually exclusive: you may have either **one mutable reference** or **any number of immutable references**, but not both simultaneously. This prevents data races at compile time.

```rust
let mut x = 42;
let r1 = &x;      // shared reference (aliasing, OK)
let r2 = &x;      // shared reference (aliasing, OK)
// let r3 = &mut x; // ERROR: cannot borrow as mutable while immutable borrows exist
println!("{r1} {r2}");
```

**Common mistake:** Holding a shared reference across a function that mutates the value.

**Related terms:** Borrow checker, Reference, Mutable reference

### Associated Item
> A function or constant defined on a type (struct, enum, or trait) that is associated with that type rather than an instance.

Associated items are called with `::` syntax: `Type::function()`. Associated functions (no `self`) serve as constructors. Associated constants are constants scoped to a type.

```rust
struct Point { x: f64, y: f64 }

impl Point {
    // Associated function (no self) — used as constructor
    fn origin() -> Point { Point { x: 0.0, y: 0.0 } }
    
    // Associated constant
    const ZERO: f64 = 0.0;
}

let p = Point::origin();
println!("{}", Point::ZERO);
```

**Common mistake:** Calling an associated function on an instance (`instance.function()`) instead of the type.

**Related terms:** Method, Trait, impl block

### Associated Type
> A type placeholder within a trait definition that implementors specify.

Associated types allow traits to declare "output types" without making the trait generic. This is useful when a trait logically produces one specific type per implementation.

```rust
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

struct Counter { count: u32 }
impl Iterator for Counter {
    type Item = u32;
    fn next(&mut self) -> Option<Self::Item> {
        self.count += 1;
        Some(self.count)
    }
}
```

**Common mistake:** Using generics when associated types are more appropriate (a trait with `Trait<T>` when each impl has exactly one `T`).

**Related terms:** Generic, Trait, impl Trait

### Atomic
> A type that provides lock-free, thread-safe operations on primitive values.

Rust provides `AtomicBool`, `AtomicI32`, `AtomicUsize`, `AtomicPtr`, etc. in `std::sync::atomic`. These use CPU-level atomic instructions and memory ordering to synchronize across threads without a mutex.

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

let counter = AtomicUsize::new(0);
// Thread-safe increment
counter.fetch_add(1, Ordering::SeqCst);
```

**Common mistake:** Using the wrong memory ordering (e.g., `Relaxed` when `AcqRel` is needed for correct synchronization).

**Related terms:** Memory ordering, Mutex, Send, Sync

---

## B

### Borrow Checker
> The part of the Rust compiler that enforces ownership and borrowing rules at compile time.

The borrow checker analyzes the lifetimes of references to ensure: (1) references never outlive their data, (2) mutable and immutable references follow the aliasing rules, and (3) data is never moved while borrowed. It's famous for being strict — and equally famous for being right.

```rust
fn main() {
    let r;
    {
        let x = 5;
        r = &x; // ERROR: `x` does not live long enough
    }
    println!("{r}");
}
```

**Common mistake:** Fighting the borrow checker instead of restructuring code to work with it.

**Related terms:** Lifetime, Ownership, Reference

### Box
> A smart pointer for heap-allocated values.

`Box<T>` allocates `T` on the heap and stores a pointer to it on the stack. It's the simplest way to transfer ownership to the heap, useful for recursive types (where the compiler needs a known size) and trait objects.

```rust
#[derive(Debug)]
enum List<T> {
    Cons(T, Box<List<T>>),
    Nil,
}

let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
```

**Common mistake:** Overusing `Box` instead of using references or other smart pointers; boxing values on the heap adds indirection and allocation overhead.

**Related terms:** Rc, Arc, Recursive type, Smart pointer

---

## C

### Clone
> A trait for explicitly creating a deep copy of a value.

`Clone` defines the `.clone()` method. Unlike `Copy`, which is implicit, `Clone` is always explicit. Smart pointers like `Rc` and `Arc` implement `Clone` by incrementing reference counts rather than deep-copying data.

```rust
#[derive(Clone)]
struct Config {
    name: String,
    version: u32,
}

let c1 = Config { name: "app".into(), version: 1 };
let c2 = c1.clone(); // deep copy
```

**Common mistake:** Calling `.clone()` in hot loops when references would suffice, causing unnecessary allocations.

**Related terms:** Copy, Ownership, Move

### Closure
> An anonymous function that can capture variables from its enclosing scope.

Closures are defined with `|params| body` syntax. They implement one of `Fn`, `FnMut`, or `FnOnce` depending on how they capture variables (by reference, mutable reference, or value). The compiler infers which trait to implement.

```rust
let x = 10;
let add_x = |y| x + y;   // captures x by reference (Fn)
let mut v = vec![1, 2];
let mut push = |val| v.push(val);  // captures v by &mut (FnMut)
let s = String::from("owned");
let consume = || drop(s); // captures s by value (FnOnce)
```

**Common mistake:** Assuming closures always implement `Fn` — capturing a variable by mutable reference or value may limit you to `FnMut` or `FnOnce`.

**Related terms:** Fn, FnMut, FnOnce, Iterator

### const
> A compile-time constant with no fixed address.

`const` items are inlined at every use site. They cannot be mutable. Unlike `static`, they don't have a fixed memory location — each use effectively copies the value.

```rust
const MAX_SIZE: usize = 1024 * 1024;
const PACKAGE_NAME: &str = "rust-mastery";
```

**Common mistake:** Using `const` for large data structures — since they're inlined, this can bloat the binary.

**Related terms:** static, compile-time evaluation

### Copy
> A marker trait indicating that a type can be duplicated by simply copying bits.

`Copy` types are implicitly cloned whenever they're moved, used as function arguments, or assigned. Only types stored entirely on the stack (no `Drop` implementation) can be `Copy`. Integers, booleans, floats, and immutable references implement `Copy`.

```rust
let x = 42;
let y = x;     // x is still valid (Copy)
println!("{x}"); // OK

let s = String::from("hello");
let t = s;      // s is moved, NOT Copy
// println!("{s}"); // ERROR: use of moved value
```

**Common mistake:** Deriving `Copy` on a type that contains a heap-allocated field like `String` or `Vec` (the compiler will catch this, but it's an important distinction to understand).

**Related terms:** Clone, Move, Drop

### Crate
> The smallest compilation unit in Rust — a library or binary.

Every crate has a root source file (`lib.rs` for library crates, `main.rs` for binary crates). Crates can depend on other crates via `Cargo.toml`. The standard library is a crate (`std`). External dependencies are also crates.

```toml
# Cargo.toml
[dependencies]
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
```

**Common mistake:** Confusing "crate" with "package" — a package can contain multiple crates (one library + multiple binaries).

**Related terms:** Module, Package, lib.rs

---

## D

### Deref
> A trait that allows a type to be treated like a reference to its inner type.

`Deref<Target = U>` enables smart pointers like `Box<T>`, `Rc<T>`, and `String` to behave like `&T` in many contexts. The compiler automatically inserts `*` dereference operations via *deref coercion*.

```rust
fn greet(name: &str) {
    println!("Hello, {name}!");
}

let s = String::from("World");
greet(&s); // &String coerces to &str via Deref
```

**Common mistake:** Implementing `Deref` on a type that isn't a smart pointer — `Deref` should only be used for types that behave like a reference.

**Related terms:** Deref coercion, Smart pointer, Auto-deref

### Destructor
> Code that runs when a value goes out of scope, freeing its resources.

In Rust, destructors are implemented via the `Drop` trait. The compiler calls `drop()` automatically when a variable exits its scope. Drop order is the reverse of declaration order for local variables.

```rust
struct Resource { id: u32 }
impl Drop for Resource {
    fn drop(&mut self) {
        println!("Resource {} released", self.id);
    }
}

let r1 = Resource { id: 1 };
let r2 = Resource { id: 2 };
// r2 drops first, then r1
```

**Common mistake:** Calling `drop()` manually and then using the value — the compiler prevents this, but understanding that `std::mem::drop` takes ownership prevents confusion.

**Related terms:** Drop, RAII, Ownership

### dyn
> A keyword for trait objects — dynamic dispatch via vtable.

`dyn Trait` represents any type that implements `Trait`. The concrete type is erased at compile time; method calls are dispatched dynamically through a vtable pointer. Trait objects are unsized and must be behind a pointer (`&dyn Trait`, `Box<dyn Trait>`).

```rust
trait Animal {
    fn speak(&self);
}

struct Dog;
impl Animal for Dog { fn speak(&self) { println!("Woof!"); } }

struct Cat;
impl Animal for Cat { fn speak(&self) { println!("Meow!"); } }

fn make_sound(animal: &dyn Animal) {
    animal.speak();
}
```

**Common mistake:** Using `dyn` Trait when a generic (`impl Trait`) would suffice — generics are monomorphized (static dispatch) and generally faster.

**Related terms:** Trait object, vtable, impl Trait, Generic

---

## E

### Enum
> A type that can be one of several variants, optionally carrying data.

Enums are Rust's algebraic data types. They're more powerful than C enums because each variant can hold named or positional fields. The compiler tracks which variant is active and ensures exhaustiveness in `match` expressions.

```rust
enum HttpStatus {
    Ok,
    NotFound,
    Error { code: u32, message: String },
}

fn describe(status: &HttpStatus) -> &str {
    match status {
        HttpStatus::Ok => "200 OK",
        HttpStatus::NotFound => "404 Not Found",
        HttpStatus::Error { code, .. } if *code >= 500 => "Server error",
        _ => "Other error",
    }
}
```

**Common mistake:** Forgetting that the compiler might lay out enums with discriminant tags, potentially wasting space — use `#[repr(...)]` for FFI enums.

**Related terms:** Option, Result, Pattern matching, Algebraic data type

### Expression
> Something that evaluates to a value.

Rust is expression-oriented. Almost everything is an expression: blocks (`{ }`), if/else, match, loops (with `break value`), and function bodies. This enables concise, functional-style code.

```rust
let status = if is_admin {
    AccessLevel::Admin
} else {
    AccessLevel::User
};

let result = loop {
    if done() { break 42; }
};
```

**Common mistake:** Forgetting the semicolon — statements end with `;` and evaluate to `()`, expressions without `;` return their value.

**Related terms:** Statement, Block, Semi-colon

---

## F

### Future
> A trait representing an asynchronous computation that may produce a value later.

The `Future` trait has one required method: `poll()`. Async runtimes like Tokio call `poll()` on futures to drive them to completion. The `async fn` syntax creates functions that return futures. The `await` expression polls a future.

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

struct MyFuture;
impl Future for MyFuture {
    type Output = i32;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<i32> {
        Poll::Ready(42)
    }
}
```

**Common mistake:** Blocking the thread inside an async function — this stalls the executor and prevents other tasks from making progress.

**Related terms:** async, await, Tokio, Pin

### Fn/FnMut/FnOnce
> The three closure traits, representing different capture modes.

- `FnOnce` — can be called once (consumes captured values)
- `FnMut` — can be called multiple times, may mutate captured values
- `Fn` — can be called multiple times, only reads captured values

```rust
fn call_once(f: impl FnOnce()) { f(); }        // can only call once
fn call_mut(f: &mut impl FnMut()) { f(); f(); } // can mutate state
fn call(f: impl Fn()) { f(); f(); }            // pure
```

**Common mistake:** Expecting a `Fn` closure when your code captures a `&mut` reference — this silently upgrades to `FnMut`.

**Related terms:** Closure, Capture

---

## G

### Generic
> A type or function parameterized over one or more types.

Generics allow writing code that works with multiple types while maintaining type safety. The compiler monomorphizes generics — generating specialized code for each concrete type — which means zero runtime overhead.

```rust
struct Pair<T, U> {
    first: T,
    second: U,
}

fn swap<T, U>(p: Pair<T, U>) -> Pair<U, T> {
    Pair { first: p.second, second: p.first }
}
```

**Common mistake:** Over-parameterizing — not every type needs a generic. Use concrete types until you need abstraction.

**Related terms:** Trait bound, Monomorphization, Associated type, impl Trait

### Guard
> A conditional expression in a match arm, using `if`.

Match guards add extra conditions to patterns, allowing complex matching logic without nested `match` or `if let`.

```rust
let x = Some(4);
match x {
    Some(n) if n % 2 == 0 => println!("Even: {n}"),
    Some(n) => println!("Odd: {n}"),
    None => (),
}
```

**Common mistake:** Using guards when a simple pattern with destructuring would suffice — guards can make code harder to read.

**Related terms:** Pattern matching, Match

---

## I

### impl Trait
> A way to specify that a type implements a trait without naming the type.

`impl Trait` can appear in argument position (universal quantification / generics) and return position (existential quantification / opaque type). In return position, the concrete type is hidden from the caller.

```rust
// Takes any type that implements Display (universal)
fn print_it(s: impl std::fmt::Display) {
    println!("{s}");
}

// Returns some type that implements Iterator (existential)
fn counter() -> impl Iterator<Item = u32> {
    (0..10).filter(|x| x % 2 == 0)
}
```

**Common mistake:** Using `impl Trait` in return position when you need to return different concrete types conditionally — use `Box<dyn Trait>` for that.

**Related terms:** Trait, dyn, Generic, Trait object

### Iterator
> A trait for producing a sequence of values.

The `Iterator` trait requires `next(&mut self) -> Option<Self::Item>`. Types implementing `Iterator` can be used with `for` loops and a rich set of combinator methods.

```rust
let numbers = vec![1, 2, 3, 4, 5];
let sum: i32 = numbers
    .iter()
    .filter(|&&x| x > 2)
    .map(|x| x * 2)
    .sum();

println!("{sum}"); // 24
```

**Common mistake:** Calling `.iter()` on a `Vec<T>` when you want to consume it — use `.into_iter()` for owned values.

**Related terms:** IntoIterator, Closure, Lazy evaluation

---

## L

### Lifetime
> The period during which a reference is valid.

Lifetimes are Rust's way of ensuring references never dangle. The compiler tracks how long each reference is valid and rejects code where a reference might outlive its data. Lifetimes are annotated with `'a`, `'b`, etc.

```rust
// 'a is the lifetime of the shortest of x or y
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

// 'static means the reference lives for the entire program
const GREETING: &'static str = "Hello";
```

**Common mistake:** Adding lifetime annotations everywhere without understanding elision rules — most lifetimes can be inferred.

**Related terms:** Lifetime elision, Borrow checker, 'static

### Lifetime Elision
> Rules that automatically infer lifetimes in function signatures.

The compiler applies these rules:
1. Each input reference gets its own lifetime
2. If there's one input lifetime, output references use it
3. If `&self` or `&mut self`, output references use its lifetime

```rust
// These are equivalent:
fn first_word(s: &str) -> &str          // elided
fn first_word<'a>(s: &'a str) -> &'a str // explicit
```

**Common mistake:** Not understanding when elision fails — methods with multiple `&T` inputs that return a reference need explicit lifetimes.

**Related terms:** Lifetime, Borrow checker, Reference

---

## M

### Match
> A control flow construct for exhaustive pattern matching.

`match` is Rust's Swiss army knife. It combines pattern matching, destructuring, and control flow. Every possible case must be covered (exhaustiveness). The compiler checks this at compile time.

```rust
enum Coin {
    Penny, Nickel, Dime, Quarter(UsState),
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("Quarter from {state:?}");
            25
        }
    }
}
```

**Common mistake:** Forgetting that `match` arms can be blocks or expressions, and that the trailing comma on the last arm is optional but conventional.

**Related terms:** Pattern, if let, while let

### Module
> A namespace that organizes code within a crate.

Modules control visibility (`pub`) and code organization. The module tree mirrors the filesystem: `mod foo` looks for `foo.rs` or `foo/mod.rs`. Items are private by default.

```rust
// src/lib.rs
pub mod network {
    pub mod client {
        pub fn connect() {}
    }
    mod server {
        fn listen() {} // private to this module
    }
}
// Access: network::client::connect()
```

**Common mistake:** Forgetting `pub` — all items are private by default, including struct fields.

**Related terms:** Crate, Package, pub, use

### Mutex
> A mutual exclusion primitive for protecting shared data across threads.

`Mutex<T>` provides interior mutability with thread-safe locking. The `.lock()` method returns a `MutexGuard` that dereferences to `&mut T`. The lock is automatically released when the guard drops.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));
let mut handles = vec![];

for _ in 0..10 {
    let counter = Arc::clone(&counter);
    handles.push(thread::spawn(move || {
        let mut val = counter.lock().unwrap();
        *val += 1;
    }));
}

for h in handles { h.join().unwrap(); }
println!("{}", *counter.lock().unwrap()); // 10
```

**Common mistake:** Holding a `MutexGuard` across an `.await` point — this can cause deadlocks in async code.

**Related terms:** Arc, RwLock, Deadlock, Send, Sync

---

## N

### Newtype Pattern
> Wrapping an existing type in a tuple struct to create a distinct type.

The newtype pattern leverages Rust's type system to create type-safe abstractions with zero runtime cost. The inner type is accessed via `.0` or by implementing `Deref`.

```rust
struct Kilometers(f64);
struct Miles(f64);

fn convert(km: Kilometers) -> Miles {
    Miles(km.0 * 0.621371)
}

let distance = Kilometers(100.0);
let miles = convert(distance);
// convert(Miles(5.0)); // ERROR: type mismatch!
```

**Common mistake:** Not implementing `Deref` or providing conversion methods, making the type hard to work with.

**Related terms:** Tuple struct, Type safety, Deref

### Non-Lexical Lifetimes (NLL)
> A borrow checker improvement where lifetimes end when a reference is last used, not at the end of the scope.

Before NLL, a borrow lasted until the end of the scope, causing unnecessary borrow checker rejections. NLL made Rust's borrow checker much more permissive and intuitive.

```rust
let mut x = 5;
let y = &x;      // borrow starts
println!("{y}");  // borrow ends here (NLL)
let z = &mut x;  // OK: y is no longer in use
```

**Common mistake:** Writing code as if NLL doesn't exist — the borrow checker is smarter than you think. Try compiling before restructuring.

**Related terms:** Borrow checker, Lifetime

---

## O

### Option
> An enum representing the presence (`Some`) or absence (`None`) of a value.

`Option<T>` is Rust's null pointer elimination. There is no `null` in Rust — nullable values are represented by `Option<T>`. The compiler forces you to handle both cases.

```rust
fn divide(numerator: f64, denominator: f64) -> Option<f64> {
    if denominator == 0.0 { None } else { Some(numerator / denominator) }
}

let result = divide(10.0, 2.0);
match result {
    Some(val) => println!("{val}"),
    None => println!("Division by zero"),
}
```

**Common mistake:** Calling `.unwrap()` on an `Option` that might be `None` — use `unwrap_or`, `unwrap_or_else`, or `?` instead.

**Related terms:** Result, Null safety, Monad

### Ownership
> The set of rules that governs memory management in Rust.

Every value in Rust has a single owner. When the owner goes out of scope, the value is dropped. Ownership can be transferred (moved) or temporarily lent (borrowed). These rules, enforced at compile time, eliminate the need for a garbage collector.

```rust
let s1 = String::from("hello");
let s2 = s1;          // s1 is MOVED to s2
// println!("{s1}");  // ERROR: s1 no longer valid
println!("{s2}");     // OK

let s3 = s2.clone();  // explicit deep copy
println!("{s2}");     // OK: s2 still valid
```

**Common mistake:** Thinking that ownership rules only apply to heap-allocated types — they apply to all types, but `Copy` types (stack-only) are implicitly copied instead of moved.

**Related terms:** Borrowing, Move, Copy, RAII

---

## P

### Package
> A Cargo project consisting of one or more crates, defined by a `Cargo.toml`.

A package can contain at most one library crate (`lib.rs`) and multiple binary crates (`src/bin/*.rs`). The package name is used as the default crate name.

```toml
# Cargo.toml
[package]
name = "my-package"
version = "0.1.0"
edition = "2024"
```

**Common mistake:** Confusing package and crate — a package may contain multiple crates, and `Cargo.toml` defines a package, not a crate.

**Related terms:** Crate, Module, Workspace

### PhantomData
> A zero-sized marker type that tells the compiler about ownership relationships PhantomData doesn't affect runtime behavior but informs the borrow checker about variance, drop check, and auto-trait implementations.

```rust
use std::marker::PhantomData;

struct Iter<'a, T> {
    ptr: *const T,
    _marker: PhantomData<&'a T>, // tells the borrow checker about the lifetime
}

impl<'a, T> Iter<'a, T> {
    fn new(ptr: *const T) -> Self {
        Iter { ptr, _marker: PhantomData }
    }
}
```

**Common mistake:** Omitting `PhantomData` when storing raw pointers — the compiler may make incorrect assumptions about drop safety and variance.

**Related terms:** Variance, Drop check, Raw pointer

### Pin
> A type that ensures its pointee cannot move in memory.

`Pin<P>` prevents moves of the underlying value. This is critical for self-referential types like futures generated by `async fn`. The async runtime pins the future in memory before polling.

```rust
use std::pin::Pin;

let mut val = 42;
let pinned = Pin::new(&mut val); // value cannot move through this reference
```

**Common mistake:** Thinking you need `Pin` in everyday code — it's almost exclusively needed for async futures and manual `Future` implementations.

**Related terms:** Unpin, Future, async

---

## R

### RAII (Resource Acquisition Is Initialization)
> A pattern where resources are tied to object lifetime; acquired in the constructor, released in the destructor.

Rust's `Drop` trait makes RAII the standard resource management pattern. Files, locks, memory, sockets — all are automatically released when the owning value goes out of scope.

```rust
use std::fs::File;
use std::io::Write;

{
    let mut file = File::create("example.txt").unwrap();
    file.write_all(b"Hello, world!").unwrap();
} // file is automatically closed here (Drop::drop)
```

**Common mistake:** Manually calling `drop()` — it's usually unnecessary and can make code harder to reason about.

**Related terms:** Drop, Ownership, Scoped resource

### Rc
> A non-atomic reference-counting smart pointer for single-threaded shared ownership.

`Rc<T>` enables multiple owners of the same data within a single thread. Cloning an `Rc` increments the reference count. When the count reaches zero, the value is dropped.

```rust
use std::rc::Rc;

let data = Rc::new(vec![1, 2, 3]);
let a = Rc::clone(&data);
let b = Rc::clone(&data);

println!("{}", Rc::strong_count(&data)); // 3
```

**Common mistake:** Using `Rc` in multithreaded code — `Rc is not Send`. Use `Arc` for thread-safety.

**Related terms:** Arc, RefCell, Reference counting

### RefCell
> A type that enforces borrowing rules at runtime instead of compile time.

`RefCell<T>` provides interior mutability for single-threaded scenarios. The runtime checks panic if you violate borrowing rules: you can't have two mutable borrows or a mutable borrow alongside an immutable borrow.

```rust
use std::cell::RefCell;

let cell = RefCell::new(5);
{
    let mut mut_ref = cell.borrow_mut();
    *mut_ref += 1;
} // mutable borrow dropped here

let imm_ref = cell.borrow();
println!("{}", *imm_ref); // 6
```

**Common mistake:** Panicking with a double borrow — always check that you're not holding a borrow when calling `borrow_mut()` again.

**Related terms:** Interior mutability, Cell, Borrow checker

### Result
> An enum representing success (`Ok`) or failure (`Err`).

`Result<T, E>` is the standard error-handling type. The `?` operator propagates errors: on `Err`, it returns early; on `Ok`, it unwraps the value. `Result` composition enables robust error handling without exceptions.

```rust
use std::fs;
use std::io;

fn read_config(path: &str) -> Result<String, io::Error> {
    let content = fs::read_to_string(path)?; // propagates error
    Ok(content)
}

fn main() {
    match read_config("config.toml") {
        Ok(config) => println!("Config: {config}"),
        Err(e) => eprintln!("Failed to read config: {e}"),
    }
}
```

**Common mistake:** Using `unwrap()` on `Result` for errors that can occur in production — always handle errors properly or use `anyhow`.

**Related terms:** Option, Error handling, anyhow, thiserror

---

## S

### Send
> A marker trait for types that can be transferred across thread boundaries.

Types that implement `Send` can safely have ownership transferred to another thread. Most types are `Send`, with exceptions like `Rc<T>`, raw pointers, and some `RefCell`-like types.

```rust
use std::thread;

let data = vec![1, 2, 3]; // Vec<i32> is Send
thread::spawn(move || {
    println!("{data:?}");
}).join().unwrap();
```

**Common mistake:** Assuming a type is `Send` when it contains raw pointers or `Rc` — check the type's documentation.

**Related terms:** Sync, Thread safety, Arc

### Slice
> A dynamically-sized view into a contiguous sequence of elements.

Slices are written `&[T]` (shared) or `&mut [T]` (mutable). They consist of a pointer and a length. Slices cannot be owned directly — they're always behind a reference.

```rust
let arr = [1, 2, 3, 4, 5];
let slice: &[i32] = &arr[1..4];
println!("{:?}", slice); // [2, 3, 4]

fn sum(slice: &[i32]) -> i32 {
    slice.iter().sum()
}
```

**Common mistake:** Confusing `&[T]` (slice reference) with `[T; N]` (fixed-size array) — they have different types and different methods.

**Related terms:** Array, Vec, DST

### Smart Pointer
> A type that acts like a pointer but provides additional metadata or capabilities.

Smart pointers implement `Deref` (so they work like references) and `Drop` (to run cleanup). Examples: `Box`, `Rc`, `Arc`, `RefCell`, `String`, `Vec` (all `Vec` methods are on `&[T]` via `Deref`).

```rust
fn takes_str(s: &str) { println!("{s}"); }

let owned = String::from("hello");
takes_str(&owned); // &String coerces to &str via Deref
```

**Common mistake:** Nesting smart pointers without understanding the performance implications (e.g., `Rc<RefCell<Vec<Box<dyn Trait>>>>`).

**Related terms:** Deref, Box, Rc, Arc, RefCell

### static
> A global variable with a fixed memory address, living for the entire program.

`static` items are initialized at compile time and have a fixed address. They must have a type that implements `Sync`. Unlike `const`, they have a single location in memory.

```rust
static APP_NAME: &str = "Rust Mastery";
static mut COUNTER: u32 = 0; // unsafe to read/write

// Safe wrapper using atomics
static VISITORS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
```

**Common mistake:** Using `static mut` — it requires `unsafe` blocks for every access. Prefer atomics or `Mutex` for mutable globals.

**Related terms:** const, Sync, LazyLock

### String vs &str
> `String` is an owned heap-allocated UTF-8 string; `&str` is a borrowed slice of UTF-8 bytes.

`String` owns its buffer and can grow. `&str` is a reference to a string slice, often a view into a `String`. Use `&str` for function parameters when you don't need ownership.

```rust
fn takes_str(s: &str) {}     // accepts both &String and &str
fn takes_string(s: String) {} // only accepts owned Strings

let s = String::from("hello");
takes_str(&s); // OK: &String coerces to &str
takes_str("hello"); // OK: &'static str
```

**Common mistake:** Using `&String` in function parameters instead of `&str` — `&str` is more flexible and efficient.

**Related terms:** String, str, DST

### Sync
> A marker trait for types that can be safely accessed from multiple threads simultaneously.

`Sync` means `&T` is `Send`. Most types are `Sync`. `Cell` and `RefCell` are not `Sync`. `Mutex<T>` is `Sync` if `T: Send`.

```rust
use std::sync::Mutex;
// Mutex<i32> is Sync

struct NotSync {
    cell: std::cell::Cell<i32>,
}
// NotSync is NOT Sync
```

**Common mistake:** Implementing `Sync` manually without understanding the safety requirements — it can introduce data races.

**Related terms:** Send, Thread safety, Arc

---

## T

### Trait
> A collection of methods defined for an unknown type, similar to interfaces in other languages.

Traits define shared behavior. They can have default implementations, associated types, associated constants, and supertraits. Traits are Rust's primary abstraction mechanism.

```rust
trait Summary {
    fn summarize(&self) -> String;
    
    fn summarize_verbose(&self) -> String {
        format!("Summary: {}", self.summarize())
    }
}

struct Article { title: String, content: String }
impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{}...", &self.content[..self.content.len().min(50)])
    }
}
```

**Common mistake:** Making traits too large — the Interface Segregation Principle applies. Prefer many small traits over one large trait.

**Related terms:** Trait bound, impl Trait, dyn Trait, Generic

### Trait Object
> An opaque type that implements a trait, enabling dynamic dispatch.

Trait objects are written `dyn Trait` and dispatch method calls through a vtable at runtime. They trade compile-time dispatch for flexibility — useful for heterogeneous collections.

```rust
trait Shape {
    fn area(&self) -> f64;
}

struct Circle(f64);
struct Rectangle(f64, f64);

impl Shape for Circle { fn area(&self) -> f64 { 3.14 * self.0 * self.0 } }
impl Shape for Rectangle { fn area(&self) -> f64 { self.0 * self.1 } }

let shapes: Vec<Box<dyn Shape>> = vec![
    Box::new(Circle(5.0)),
    Box::new(Rectangle(3.0, 4.0)),
];

for shape in &shapes {
    println!("Area: {}", shape.area());
}
```

**Common mistake:** Using `dyn` Trait when static dispatch (`impl Trait` or generics) would be faster — trait objects add indirection and prevent inlining.

**Related terms:** dyn, vtable, impl Trait, Object safety

### Tuple
> A fixed-length ordered collection of values of possibly different types.

Tuples are written `(T1, T2, ...)`. They're useful for returning multiple values from a function, destructuring patterns, and as a lightweight struct alternative.

```rust
fn split_at(s: &str, mid: usize) -> (&str, &str) {
    (&s[..mid], &s[mid..])
}

let (left, right) = split_at("hello world", 5);
println!("({left}, {right})"); // (hello,  world)
```

**Common mistake:** Using tuples with many fields instead of a struct — structs with named fields are more maintainable.

**Related terms:** Struct, Destructuring

---

## U

### Unsafe
> A keyword that enables operations the compiler cannot verify as safe.

Unsafe code can: dereference raw pointers, call `unsafe` functions (like FFI), implement `unsafe` traits, and access `static mut`. Unsafe doesn't mean dangerous — it means the compiler trusts you to uphold the invariants.

```rust
unsafe {
    let ptr = 0xdeadbeef as *const i32;
    // This WILL crash — just an example
    // println!("{}", *ptr);
}

// Safe abstraction around unsafe code
fn split_at_mut<T>(slice: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = slice.len();
    let ptr = slice.as_mut_ptr();
    assert!(mid <= len);
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}
```

**Common mistake:** Wrapping everything in one large `unsafe { }` block — keep unsafe blocks small and document why each invariant is upheld.

**Related terms:** Raw pointer, FFI, Soundness

---

## V

### Variadic
> Functions that accept a variable number of arguments (not supported in safe Rust).

Rust does not support variadic functions in safe code. Variadic FFI functions are `unsafe` via `extern "C"`. Variable arguments are handled through macros (e.g., `vec![]`, `println!`) or iterators.

```rust
// FFI variadic function
extern "C" {
    fn printf(fmt: *const u8, ...) -> i32;
}
```

**Related terms:** FFI, Macro

### Variance
> How subtyping relationships of generic types propagate to their parameters.

- **Covariant**: `F<Sub> <: F<Super>` (e.g., `&'a T` is covariant in `'a` and `T`)
- **Invariant**: no subtyping (e.g., `&mut T` is invariant in `T`)
- **Contravariant**: reversed subtyping (e.g., `fn(T)` is contravariant in `T`)

```rust
fn takes_static(_: &'static str) {}
fn takes_any<'a>(s: &'a str) {
    takes_static(s); // ERROR: 'a may not outlive 'static
}
```

**Related terms:** Lifetime, Subtyping, PhantomData

---

## W

### while let
> A concise loop for pattern matching until a condition fails.

`while let` repeatedly executes a block as long as a pattern matches, making it ideal for iterator-like patterns and state machines.

```rust
let mut stack = vec![1, 2, 3, 4, 5];

while let Some(top) = stack.pop() {
    println!("{top}");
}

// Without while let:
// loop {
//     match stack.pop() {
//         Some(top) => println!("{top}"),
//         None => break,
//     }
// }
```

**Common mistake:** Using `loop { match ... { ... } }` when `while let` would be more idiomatic.

**Related terms:** Match, if let, Pattern

### Workspace
> A collection of related Cargo packages managed as a group.

Workspaces share a single `Cargo.lock` and target directory. They enable organizing large projects into smaller crates with separate compilation. Dependencies are shared across the workspace.

```toml
# Cargo.toml (workspace root)
[workspace]
members = [
    "beginner/*",
    "intermediate/*",
    "advanced/*",
    "projects/*",
]

[dependencies]
tokio = "1"
```

**Common mistake:** Forgetting that workspace member `Cargo.toml` files should not have `[package]` fields that conflict — each must have a unique `name`.

**Related terms:** Package, Crate

---

## Z

### Zero-Cost Abstraction
> A higher-level construct that compiles down to the same machine code as the hand-written low-level equivalent.

Rust's iterators, closures, generics, and `match` expressions are zero-cost abstractions. The compiler monomorphizes generics and optimizes iterator chains into tight loops. You rarely pay for what you don't use.

```rust
// This compiles to the same ASM as a hand-written loop
let sum: i32 = (0..1000)
    .filter(|x| x % 2 == 0)
    .map(|x| x * x)
    .sum();
```

**Common mistake:** Hand-optimizing code that the compiler already handles — write idiomatic Rust and let the compiler do its job.

**Related terms:** Monomorphization, Inlining, Optimization

### Zero-Sized Type (ZST)
> A type that occupies no space in memory.

Unit `()`, `PhantomData`, empty structs (`struct Nothing;`), and arrays of zero length (`[u8; 0]`) are ZSTs. The compiler optimizes them away — they exist only at the type level.

```rust
struct Nothing; // ZST

let array: [(); 10] = [(); 10]; // 10 ZSTs — takes 0 bytes
println!("{}", std::mem::size_of::<Nothing>()); // 0
```

**Common mistake:** Expecting ZST fields to have unique addresses — they don't, so you can't distinguish between them by pointer.

**Related terms:** PhantomData, Unit type, Marker type
