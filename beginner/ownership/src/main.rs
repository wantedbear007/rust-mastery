//! # Ownership in Rust
//!
//! Ownership is Rust's most unique feature and enables memory safety
//! without a garbage collector.
//!
//! ## The Three Rules of Ownership:
//! 1. Each value in Rust has an **owner**.
//! 2. There can only be **one owner** at a time.
//! 3. When the owner goes out of scope, the value is **dropped** (freed).
//!
//! ## Memory Layout Diagrams
//!
//! ```text
//! Stack vs Heap:
//!
//!   Stack (fixed size, LIFO):      Heap (dynamic, allocated on demand):
//!   +----------------------+       +----------------------+
//!   | i32: 42             |       | String contents      |
//!   | f64: 3.14           |       | "Hello, world!"      |
//!   | ptr ────────────────|───►   +----------------------+
//!   | len: 13             |
//!   | cap: 13             |
//!   +----------------------+
//!
//! Move semantics:
//!   let s1 = String::from("hello");
//!   let s2 = s1;  // s1 is MOVED to s2; s1 is invalidated
//!
//!   Before move:                    After move:
//!   s1: [ptr]──►["hello"]           s1: INVALID
//!   s2: [uninit]                    s2: [ptr]──►["hello"]
//!
//! Clone (deep copy):
//!   let s1 = String::from("hello");
//!   let s2 = s1.clone();
//!
//!   s1: [ptr]──►["hello"]
//!   s2: [ptr]──►["hello"]  (separate allocation)
//! ```

fn main() {
    // ──────────────────────────────────────────────
    // 1. OWNERSHIP RULES BASICS
    // ──────────────────────────────────────────────
    println!("═══ Ownership Basics ═══");

    // `s` owns the String value
    let s = String::from("hello");
    println!("s owns the string: {s}");
    // When `s` goes out of scope, Rust calls `drop` automatically,
    // freeing the heap memory.

    // ──────────────────────────────────────────────
    // 2. MOVE SEMANTICS
    // ──────────────────────────────────────────────
    println!("\n═══ Move Semantics ═══");

    let s1 = String::from("hello");
    let s2 = s1; // Ownership MOVES from s1 to s2

    // println!("{s1}"); // COMPILE ERROR: s1 is no longer valid!
    println!("s2 owns the string after move: {s2}");

    // After the move:
    // - s1 is logically "invalidated" (its memory is no longer tracked)
    // - s2 now owns the heap allocation
    // - No double-free possible at compile time

    // Move with functions:
    let s3 = String::from("world");
    take_ownership(s3);
    // s3 is now invalid! The value was moved into the function.
    // println!("{s3}"); // COMPILE ERROR

    // ──────────────────────────────────────────────
    // 3. CLONE (DEEP COPY)
    // ──────────────────────────────────────────────
    println!("\n═══ Clone (Deep Copy) ═══");

    let s4 = String::from("clone me");
    let s5 = s4.clone(); // Deep copy: both heap and stack data
    println!("s4: {s4}"); // still valid!
    println!("s5: {s5}"); // independent copy

    // Visual:
    // s4: [ptr]──►["clone me"]
    // s5: [ptr]──►["clone me"]  ← separate allocation

    // ──────────────────────────────────────────────
    // 4. COPY TRAIT (STACK-ONLY TYPES)
    // ──────────────────────────────────────────────
    println!("\n═══ Copy Types (Stack-Only) ═══");

    // Integers, booleans, floats, and chars implement the Copy trait.
    // These types are stored entirely on the stack, so copying is trivial.
    // Copy types are *always* copied, never moved.

    let a = 42;         // i32: Copy
    let b = a;          // a is COPIED, not moved
    println!("a: {a}, b: {b}"); // Both valid!

    let flag = true;    // bool: Copy
    let flag2 = flag;
    println!("flag: {flag}, flag2: {flag2}");

    let pi = 3.14;      // f64: Copy
    let pi2 = pi;
    println!("pi: {pi}, pi2: {pi2}");

    let ch = 'R';       // char: Copy
    let ch2 = ch;
    println!("ch: {ch}, ch2: {ch2}");

    // Tuple of Copy types is also Copy:
    let tup = (1, true, 3.14);
    let tup2 = tup;
    println!("tup: {tup:?}, tup2: {tup2:?}");

    // ──────────────────────────────────────────────
    // 5. OWNERSHIP IN FUNCTIONS
    // ──────────────────────────────────────────────
    println!("\n═══ Ownership in Functions ═══");

    let s6 = String::from("owned by main");
    takes_and_drops(s6);
    // s6 is gone! The value was dropped in the function.
    // println!("{s6}"); // COMPILE ERROR

    // ──────────────────────────────────────────────
    // 6. RETURNING OWNERSHIP
    // ──────────────────────────────────────────────
    println!("\n═══ Returning Ownership ═══");

    let s7 = String::from("give me back");
    let s8 = takes_and_returns(s7);
    // s7 is moved, but we get ownership back in s8
    println!("s8 now owns the string: {s8}");

    // Multiple returns with tuples:
    let s9 = String::from("hello");
    let (s10, len) = give_ownership_back(s9);
    println!("String: {s10}, length: {len}");
    // s9 is invalid; s10 owns it now.

    // ──────────────────────────────────────────────
    // 7. STACK VS HEAP DEMONSTRATION
    // ──────────────────────────────────────────────
    println!("\n═══ Stack vs Heap ═══");

    // Stack-only (i32):
    let stack_int = 42;
    // The entire value lives on the stack (4 bytes).
    // No heap allocation.

    // Heap-allocated (String):
    let heap_string = String::from("Rust 🦀");
    // On the stack: [ptr, len, cap]  (24 bytes on 64-bit)
    // On the heap:  "Rust 🦀"        (variable length, UTF-8)
    println!("stack_int (on stack): {stack_int}");
    println!("heap_string (ptr on stack, data on heap): {heap_string}");

    // ──────────────────────────────────────────────
    // 8. DROP EXPLICITLY
    // ──────────────────────────────────────────────
    println!("\n═══ Explicit Drop ═══");

    let temp = String::from("temporary");
    println!("Before drop: {temp}");
    drop(temp); // Explicitly free the memory
    // println!("{temp}"); // COMPILE ERROR: temp was dropped
    println!("temp was explicitly dropped above");

    // ──────────────────────────────────────────────
    // 9. REAL-WORLD ANALOGY
    // ──────────────────────────────────────────────
    println!("\n═══ Real-World Analogy: Library Book ═══");
    println!("Ownership is like a library book:");
    println!("  - Only one person can check out a book at a time (one owner)");
    println!("  - When you return it (out of scope), it's available again");
    println!("  - You can make a photocopy (Clone) and keep the original");
    println!("  - A small notecard (Copy type) you can just duplicate freely");
    println!("  - You can lend it to a friend (move), but then you can't use it");

    // ──────────────────────────────────────────────
    // 10. SUMMARY
    // ──────────────────────────────────────────────
    println!("\n═══ Summary ═══");
    println!("✓ Each value has exactly one owner");
    println!("✓ Move transfers ownership; old binding is invalidated");
    println!("✓ Clone makes a deep (heap+stack) copy");
    println!("✓ Copy types (ints, bools, floats, chars) are always copied");
    println!("✓ Function calls transfer or return ownership");
    println!("✓ When owner goes out of scope, drop() is called automatically");
    println!("✓ Stack: fixed size, fast. Heap: dynamic, needs ownership tracking");
}

/// Takes ownership of the String and immediately drops it.
fn take_ownership(s: String) {
    println!("take_ownership received: {s}");
    // s is dropped here (memory freed)
}

/// Takes ownership and returns it back.
fn takes_and_returns(s: String) -> String {
    println!("takes_and_returns received: {s}");
    s // Ownership returned to caller
}

/// Takes ownership, prints, and drops the value.
fn takes_and_drops(s: String) {
    println!("takes_and_drops drops: {s}");
    // s is dropped here
}

/// Takes ownership, computes length, returns both string and length.
fn give_ownership_back(s: String) -> (String, usize) {
    let len = s.len();
    (s, len)
}
