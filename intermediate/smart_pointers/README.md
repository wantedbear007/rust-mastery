# Rust Smart Pointers

**File:** `src/main.rs`

## What Are Smart Pointers?

Smart pointers are data structures that act like pointers but also provide **additional metadata and capabilities**. Unlike regular references (`&T`), smart pointers **own** the data they point to. Rust's standard library provides a rich set of smart pointers for different ownership and concurrency patterns.

The foundation of all smart pointers is implementing the `Deref` and `Drop` traits:

| Trait | Purpose |
|---|---|
| `Deref` | Allows `*` dereferencing; enables method calls via auto-deref |
| `Drop` | Runs cleanup code when the value goes out of scope |

---

## `Box<T>` — Heap Allocation

`Box<T>` is the simplest smart pointer. It allocates data on the **heap** while keeping the pointer on the stack. Use it when:

- You need a **recursive type** (size unknown at compile time)
- You want to **transfer ownership** of large data without copying
- You need a **trait object** (`Box<dyn Trait>`)

```rust
// Recursive type requires indirection:
enum List<T> {
    Cons(T, Box<List<T>>),
    Nil,
}

let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));

// Trait object:
let objects: Vec<Box<dyn std::fmt::Display>> = vec![
    Box::new(42),
    Box::new("hello"),
    Box::new(3.14),
];
```

### Performance Characteristics

| Operation | Cost |
|---|---|
| Allocation | One heap allocation (like `malloc`) |
| Dereference | Zero-cost (just follows the pointer) |
| Drop | One heap deallocation (like `free`) |
| Size | `usize` (one machine word) |

---

## `Rc<T>` — Reference Counted

`Rc<T>` enables **shared ownership** within a single thread. It keeps a reference count; when the count reaches zero, the data is dropped.

```rust
use std::rc::Rc;

let data = Rc::new(vec![1, 2, 3]);
let a = Rc::clone(&data); // increments ref count
let b = Rc::clone(&data); // increments ref count

println!("{}", Rc::strong_count(&data)); // 3

drop(a); // decrements
println!("{}", Rc::strong_count(&data)); // 2
```

### When to Use `Rc`

- Graph structures where a node has multiple parents
- UI widget trees with shared styles
- Any scenario with **single-threaded** shared ownership

**Tradeoff:** `Rc` is NOT thread-safe (`!Send`). Use `Arc` for multi-threaded code.

---

## `Arc<T>` — Atomic Reference Counted

`Arc<T>` is the **thread-safe** version of `Rc`. It uses atomic operations for reference count updates, which have a small performance cost.

```rust
use std::sync::Arc;
use std::thread;

let data = Arc::new(vec![1, 2, 3]);
let mut handles = vec![];

for _ in 0..3 {
    let data = Arc::clone(&data);
    handles.push(thread::spawn(move || {
        println!("{:?}", data);
    }));
}
```

---

## `Cell<T>` and `RefCell<T>` — Interior Mutability

Interior mutability allows **mutating data through shared (immutable) references**. This is forbidden by Rust's standard borrowing rules but is safe when enforced at runtime (via borrow checking at runtime instead of compile time).

### `Cell<T>`

Works only for `Copy` types. Provides `.get()` and `.set()` — no references needed:

```rust
use std::cell::Cell;

let c = Cell::new(42);
c.set(10);
let v = c.get(); // returns 10
```

### `RefCell<T>`

Works for any `T`. Provides `Ref` and `RefMut` via runtime borrow checking:

```rust
use std::cell::RefCell;

let data = RefCell::new(vec![1, 2, 3]);
let mut borrowed = data.borrow_mut(); // runtime borrow check
borrowed.push(4);
drop(borrowed);

println!("{:?}", data.borrow()); // prints [1, 2, 3, 4]
```

`RefCell` **panics** if you violate borrow rules at runtime:

```rust
let data = RefCell::new(42);
let _mut1 = data.borrow_mut();
let _mut2 = data.borrow_mut(); // PANIC! already mutably borrowed
```

---

## `Mutex<T>` and `RwLock<T>` — Thread-Safe Interior Mutability

| Type | Mechanism | Best For |
|---|---|---|
| `Mutex<T>` | Mutual exclusion (lock) | Simple exclusive access |
| `RwLock<T>` | Read-write lock | Many readers, few writers |

```rust
use std::sync::{Arc, Mutex};

let counter = Arc::new(Mutex::new(0));
let mut handles = vec![];

for _ in 0..10 {
    let counter = Arc::clone(&counter);
    handles.push(thread::spawn(move || {
        let mut num = counter.lock().unwrap();
        *num += 1;
    }));
}
```

```rust
use std::sync::RwLock;

let lock = RwLock::new(vec![1, 2, 3]);

// Multiple readers allowed simultaneously
let r1 = lock.read().unwrap();
let r2 = lock.read().unwrap();

// Writer blocks until all readers drop
drop(r1);
drop(r2);
let mut w = lock.write().unwrap();
w.push(4);
```

---

## The `Deref` and `Drop` Traits

### `Deref`

Allows smart pointers to be treated like references. The compiler uses **deref coercion** to automatically convert `&Box<T>`, `&Rc<T>`, etc. to `&T`:

```rust
use std::ops::Deref;

struct MyBox<T>(T);

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

fn hello(name: &str) {
    println!("Hello, {name}!");
}

let m = MyBox(String::from("Rust"));
hello(&m); // &MyBox<String> -> &String -> &str (deref coercion)
```

### `Drop`

Runs when the smart pointer goes out of scope. All smart pointers implement `Drop` to free resources:

```rust
impl<T> Drop for MyBox<T> {
    fn drop(&mut self) {
        // cleanup
    }
}
```

---

## Reference Counting Cycles (Weak)

`Rc` and `Arc` use **strong references** — as long as any strong reference exists, the data lives. Strong reference cycles cause **memory leaks** because the count never reaches zero:

```rust
use std::rc::Rc;
use std::cell::RefCell;

struct Node {
    value: i32,
    children: RefCell<Vec<Rc<Node>>>,
    // parent: RefCell<Rc<Node>>, // LEAK! Creates cycle
}
```

### `Weak<T>` — Breaking Cycles

`Weak<T>` holds a **non-owning** reference. It does not increment the strong count:

```rust
use std::rc::{Rc, Weak};
use std::cell::RefCell;

struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

let leaf = Rc::new(Node {
    value: 3,
    parent: RefCell::new(Weak::new()),
    children: RefCell::new(vec![]),
});

let branch = Rc::new(Node {
    value: 5,
    parent: RefCell::new(Weak::new()),
    children: RefCell::new(vec![Rc::clone(&leaf)]),
});

*leaf.parent.borrow_mut() = Rc::downgrade(&branch);
```

`Weak::upgrade()` returns `Option<Rc<T>>` — `None` if the data has been dropped.

---

## When to Use Each

| Need | Solution |
|---|---|
| Heap allocation, ownership | `Box<T>` |
| Shared ownership, single-threaded | `Rc<T>` |
| Shared ownership, multi-threaded | `Arc<T>` |
| Interior mutability, single-threaded, `Copy` type | `Cell<T>` |
| Interior mutability, single-threaded, non-`Copy` | `RefCell<T>` |
| Interior mutability, multi-threaded | `Mutex<T>` or `RwLock<T>` |
| Break reference cycles | `Weak<T>` |
| Immutable shared access | `&T` reference |
| Mutable exclusive access | `&mut T` reference |

---

## Running

```bash
cargo run -p intermediate-smart-pointers
```
