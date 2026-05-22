// ============================================================================
// INTERMEDIATE: Smart Pointers Deep Dive
// ============================================================================
//
// Smart pointers are data structures that act like pointers but also have
// additional metadata and capabilities. They implement Deref (so they can
// be used like references) and Drop (so they can clean up resources).
//
// Key smart pointers:
//   Box<T>         — heap allocation, single ownership
//   Rc<T>          — reference counting (shared ownership, single-threaded)
//   RefCell<T>     — interior mutability with runtime borrow checking
//   Rc<RefCell<T>> — shared ownership + interior mutability
//   Arc<T>         — atomic reference counting (thread-safe)
//   Mutex<T>       — interior mutability with thread safety
// ============================================================================

use std::cell::RefCell;
use std::fmt::Display;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

// ============================================================================
// 1. Box<T> — Heap Allocation
// ============================================================================

/// Box is the simplest smart pointer. It allocates data on the heap and
/// owns it exclusively. When the Box is dropped, the heap data is freed.
pub fn box_demo() {
    println!("=== 1. Box<T> — Heap Allocation ===");

    // Allocate an i32 on the heap.
    let heap_num = Box::new(42);
    println!("  Box<i32> on heap: {}", heap_num);
    // Deref coercion allows using Box<T> like &T.
    println!("  Via deref: {}", *heap_num);
    // Memory layout: stack holds the pointer, heap holds the value.

    // Box for trait objects (dynamic dispatch).
    let objects: Vec<Box<dyn Display>> = vec![
        Box::new(42),
        Box::new(3.14),
        Box::new("hello"),
        Box::new(String::from("vec![1, 2, 3]")),
    ];
    println!("  Trait objects via Box<dyn Display>:");
    for (i, obj) in objects.iter().enumerate() {
        println!("    [{}] {}", i, obj);
    }

    // Recursive types REQUIRE Box (otherwise size would be infinite).
    // See: the cons list example below.

    // Size comparison: Box<T> is always the size of a pointer.
    println!("  size_of::<Box<i32>>() = {} bytes", std::mem::size_of::<Box<i32>>());
    println!("  size_of::<i32>()      = {} bytes", std::mem::size_of::<i32>());
}

// ============================================================================
// 2. Recursive Type with Box
// ============================================================================

/// A cons list using Box — without Box, the compiler couldn't determine
/// the size of List at compile time (it would be infinite).
#[derive(Debug)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    pub fn from_vec(values: &[i32]) -> List {
        let mut list = List::Nil;
        for &v in values.iter().rev() {
            list = List::Cons(v, Box::new(list));
        }
        list
    }

    pub fn to_vec(&self) -> Vec<i32> {
        let mut result = Vec::new();
        let mut current = self;
        while let List::Cons(val, next) = current {
            result.push(*val);
            current = next;
        }
        result
    }
}

pub fn recursive_type_demo() {
    println!("\n=== 2. Recursive Type (Cons List) with Box ===");

    let list = List::from_vec(&[1, 2, 3, 4, 5]);
    println!("  Cons list: {:?}", list);
    println!("  As vec: {:?}", list.to_vec());
}

// ============================================================================
// 3. Rc<T> — Reference Counting
// ============================================================================

/// Rc<T> enables shared ownership (multiple owners) in single-threaded
/// code. It uses reference counting: cloning an Rc increments the strong
/// count; dropping one decrements it. When the count reaches zero, the
/// value is dropped.
pub fn rc_demo() {
    println!("\n=== 3. Rc<T> — Reference Counting ===");

    let shared = Rc::new(String::from("shared data"));
    println!("  Initial strong count: {}", Rc::strong_count(&shared));

    {
        let clone1 = Rc::clone(&shared); // or shared.clone()
        let clone2 = Rc::clone(&shared);
        println!("  After 2 clones: strong count = {}", Rc::strong_count(&shared));

        // All three Rc's point to the same heap data.
        println!("  clone1: {}", clone1);
        println!("  clone2: {}", clone2);
    } // clone1 and clone2 dropped here

    println!("  After drops: strong count = {}", Rc::strong_count(&shared));

    // Weak references: Rc::downgrade gives a Weak<T> that doesn't prevent
    // deallocation. Useful for avoiding reference cycles.
    let weak = Rc::downgrade(&shared);
    println!("  Weak count: {}", Rc::weak_count(&shared));
    // Weak::upgrade returns Some if the value is still alive, None if dropped.
    match weak.upgrade() {
        Some(val) => println!("  Weak upgraded: {}", val),
        None => println!("  Weak: value dropped"),
    }
}

// ============================================================================
// 4. RefCell<T> — Interior Mutability
// ============================================================================

/// RefCell<T> enforces borrowing rules at RUNTIME instead of compile time.
/// It provides borrow() -> Ref<T> and borrow_mut() -> RefMut<T>.
///
/// Use when:
///   - You know the borrow rules are satisfied but the compiler can't prove it.
///   - You need mutability inside a value that's behind a shared reference.
///
/// WARNING: RefCell panics if borrow rules are violated at runtime.

pub fn ref_cell_demo() {
    println!("\n=== 4. RefCell<T> — Interior Mutability ===");

    let cell = RefCell::new(42);

    // Immutable borrow.
    {
        let borrow = cell.borrow();
        println!("  RefCell value: {}", *borrow);
        // Multiple immutable borrows ARE allowed (same as compile-time rules).
    } // borrow dropped here

    // Mutable borrow.
    {
        let mut borrow_mut = cell.borrow_mut();
        *borrow_mut += 10;
        println!("  RefCell after mutate: {}", *borrow_mut);
    } // borrow_mut dropped here

    // Verify the change.
    println!("  RefCell final value: {}", *cell.borrow());

    // THE FOLLOWING WOULD PANIC (commented out):
    // let mut ref1 = cell.borrow_mut();
    // let mut ref2 = cell.borrow_mut(); // PANIC: already mutably borrowed
    // This panic is the runtime cost of RefCell — no compile-time guarantee.
    println!("  (Runtime borrow checking — double borrow_mut would panic)");

    // Real-world use: Rc<RefCell<T>> for shared mutable state.
}

// ============================================================================
// 5. Rc<RefCell<T>> — Shared Mutable State
// ============================================================================

/// Combining Rc (shared ownership) with RefCell (interior mutability).
/// This is a common pattern for shared mutable state in single-threaded
/// applications (e.g., UI state, configuration).
pub fn rc_refcell_demo() {
    println!("\n=== 5. Rc<RefCell<T>> — Shared Mutable State ===");

    let shared = Rc::new(RefCell::new(0));

    // Simulate multiple access to shared state.
    for i in 0..5 {
        let clone = Rc::clone(&shared);
        // In real code, you'd use a thread or callback; here we just
        // apply mutations directly to demonstrate the pattern.
        let mut val = clone.borrow_mut();
        *val += i;
        // Since we're not in separate threads, this is fine.
        println!("  After adding {}: {}", i, *val);
    }

    println!("  Final shared value: {}", *shared.borrow());
}

// ============================================================================
// 6. Arc<T> — Thread-Safe Reference Counting
// ============================================================================

/// Arc is like Rc but uses atomic operations for thread safety. It's
/// safe to share across threads. Use Arc when you need shared ownership
/// in a concurrent context.

pub fn arc_demo() {
    println!("\n=== 6. Arc<T> — Thread-Safe Reference Counting ===");

    let shared = Arc::new(42);
    let mut handles = vec![];

    for i in 0..4 {
        let arc_clone = Arc::clone(&shared);
        handles.push(thread::spawn(move || {
            println!("  Thread {} sees: {}", i, arc_clone);
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("  Arc strong count after threads: {}", Arc::strong_count(&shared));
}

// ============================================================================
// 7. Arc<Mutex<T>> — Thread-Safe Mutable State
// ============================================================================

/// Arc + Mutex is the standard pattern for shared mutable state across
/// threads. Mutex ensures mutual exclusion (only one thread accesses the
/// data at a time).

pub fn arc_mutex_demo() {
    println!("\n=== 7. Arc<Mutex<T>> — Thread-Safe Mutable State ===");

    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter_clone = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut num = counter_clone.lock().unwrap();
            *num += 1;
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("  Counter: {} (should be 10)", *counter.lock().unwrap());

    // Mutex poison: if a thread panics while holding the lock, the Mutex
    // becomes "poisoned". Subsequent lock() calls return Err.
    println!("  (Mutex poisoning: if a thread panics, the mutex is poisoned)");
}

// ============================================================================
// 8. The Deref Trait
// ============================================================================

/// Smart pointers implement Deref so they can be used like regular
/// references. Deref coercion automatically converts &SmartPtr<T> to &T
/// when needed.

/// A minimal custom smart pointer to demonstrate Deref.
pub struct MyBox<T>(T);

impl<T> MyBox<T> {
    pub fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> std::ops::Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0 // return a reference to the inner value
    }
}

// DerefMut for mutable deref.
impl<T> std::ops::DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

pub fn deref_demo() {
    println!("\n=== 8. The Deref Trait ===");

    let x = MyBox::new(5);

    // Deref coercion: &MyBox<i32> → &i32
    fn takes_ref(x: &i32) {
        println!("  takes_ref: {}", x);
    }
    takes_ref(&x);

    // Without Deref, we'd have to write:
    takes_ref(&(*x)); // manually dereference

    // Deref coercion works with method calls too:
    let s = MyBox::new(String::from("hello"));
    // &MyBox<String> → &String → &str (due to String's Deref)
    fn takes_str(s: &str) {
        println!("  takes_str: {}", s);
    }
    takes_str(&s);

    // Mutable deref:
    let mut y = MyBox::new(10);
    *y += 5; // deref_mut
    println!("  MyBox after mutable deref: {}", *y);
}

// ============================================================================
// 9. The Drop Trait
// ============================================================================

/// Drop is called when a value goes out of scope. Smart pointers use it
/// to free resources (heap memory, file handles, locks, etc.).

struct CustomDrop {
    name: String,
}

impl CustomDrop {
    fn new(name: &str) -> Self {
        println!("    CustomDrop '{}' created", name);
        CustomDrop {
            name: name.to_string(),
        }
    }
}

impl Drop for CustomDrop {
    fn drop(&mut self) {
        println!("    Dropping CustomDrop '{}'", self.name);
    }
}

pub fn drop_demo() {
    println!("\n=== 9. The Drop Trait ===");

    let a = CustomDrop::new("A");
    {
        let _b = CustomDrop::new("B");
        println!("    Inside inner scope");
    } // _b dropped here
    println!("    Back in outer scope");

    // Manual drop with std::mem::drop.
    let c = CustomDrop::new("C");
    drop(c); // explicitly dropped here
    println!("    c has been manually dropped");

    drop(a); // a dropped here (or would be at end of scope)
    println!("    (end of drop_demo)");
}

// ============================================================================
// 10. COMPARISON: When to Use Each
// ============================================================================

pub fn comparison_demo() {
    println!("\n=== 10. Comparison: When to Use Each ===");

    println!("  ┌─────────────────┬─────────────────────────────────────────┐");
    println!("  │ Smart Pointer   │  Best Use Case                          │");
    println!("  ├─────────────────┼─────────────────────────────────────────┤");
    println!("  │ Box<T>          │  Single owner, heap allocation,         │");
    println!("  │                 │  trait objects, recursive types          │");
    println!("  ├─────────────────┼─────────────────────────────────────────┤");
    println!("  │ Rc<T>           │  Shared ownership (read-only),           │");
    println!("  │                 │  single-threaded, graphs, DAGs           │");
    println!("  ├─────────────────┼─────────────────────────────────────────┤");
    println!("  │ RefCell<T>      │  Interior mutability, runtime borrow     │");
    println!("  │                 │  checking, single-threaded               │");
    println!("  ├─────────────────┼─────────────────────────────────────────┤");
    println!("  │ Rc<RefCell<T>>  │  Shared MUTABLE state, single-threaded  │");
    println!("  │                 │  trees, UI components                    │");
    println!("  ├─────────────────┼─────────────────────────────────────────┤");
    println!("  │ Arc<T>          │  Shared ownership, multi-threaded,       │");
    println!("  │                 │  read-only concurrent data               │");
    println!("  ├─────────────────┼─────────────────────────────────────────┤");
    println!("  │ Arc<Mutex<T>>   │  Shared MUTABLE state, multi-threaded   │");
    println!("  │                 │  counters, shared resources              │");
    println!("  └─────────────────┴─────────────────────────────────────────┘");
}

// ============================================================================
// MAIN
// ============================================================================

fn main() {
    println!("============================================================");
    println!("  INTERMEDIATE: Smart Pointers Deep Dive");
    println!("============================================================");

    box_demo();
    recursive_type_demo();
    rc_demo();
    ref_cell_demo();
    rc_refcell_demo();
    arc_demo();
    arc_mutex_demo();
    deref_demo();
    drop_demo();
    comparison_demo();

    println!("\n============================================================");
    println!("  All smart pointer demonstrations completed.");
    println!("============================================================");
}
