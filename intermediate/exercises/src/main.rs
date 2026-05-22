// ============================================================================
// INTERMEDIATE: Exercises with Tests
// ============================================================================
//
// Each exercise consists of:
//   1. A PROBLEM comment describing what to implement.
//   2. A solution function that passes the test.
//   3. A `#[test]` in the `mod tests` block at the bottom.
//
// Run tests with: cargo test -p intermediate-exercises
// ============================================================================

// ============================================================================
// EXERCISE 1: Generic Sort
// ============================================================================
//
// PROBLEM: Write a function `generic_sort` that sorts any mutable slice
// whose elements implement `Ord`. Then write a generic `SortedPair` struct
// that holds two items in sorted order.

/// Sorts any `&mut [T]` where `T: Ord`.
pub fn generic_sort<T: Ord>(slice: &mut [T]) {
    slice.sort();
}

/// Holds two items in ascending order.
#[derive(Debug, PartialEq, Eq)]
pub struct SortedPair<T: Ord> {
    first: T,
    second: T,
}

impl<T: Ord> SortedPair<T> {
    pub fn new(a: T, b: T) -> Self {
        if a <= b {
            SortedPair { first: a, second: b }
        } else {
            SortedPair { first: b, second: a }
        }
    }

    pub fn first(&self) -> &T {
        &self.first
    }

    pub fn second(&self) -> &T {
        &self.second
    }
}

// ============================================================================
// EXERCISE 2: Custom Iterator
// ============================================================================
//
// PROBLEM: Create a `Fibonacci` struct that implements `Iterator<Item = u64>`.
// It should produce the Fibonacci sequence (0, 1, 1, 2, 3, 5, 8, ...).

/// An iterator over the Fibonacci sequence.
pub struct Fibonacci {
    current: u64,
    next: u64,
    max: Option<u64>,
}

impl Fibonacci {
    /// Creates a new infinite Fibonacci iterator.
    pub fn new() -> Self {
        Fibonacci {
            current: 0,
            next: 1,
            max: None,
        }
    }

    /// Creates a Fibonacci iterator that stops after exceeding `max`.
    pub fn with_max(max: u64) -> Self {
        Fibonacci {
            current: 0,
            next: 1,
            max: Some(max),
        }
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        // Check if we've exceeded the max bound.
        if let Some(max) = self.max {
            if self.current > max {
                return None;
            }
        }

        let result = self.current;
        // Compute the next Fibonacci number.
        let new_next = self.current + self.next;
        self.current = self.next;
        self.next = new_next;

        Some(result)
    }
}

impl Default for Fibonacci {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// EXERCISE 3: Lifetime-Parameterized Struct
// ============================================================================
//
// PROBLEM: Create a struct `RefPair<'a, T>` that holds two references with
// the same lifetime. Provide a method that returns the longer (or equal)
// string when T is `str`.

/// Holds two references with the same lifetime `'a`.
pub struct RefPair<'a, T: ?Sized> {
    pub first: &'a T,
    pub second: &'a T,
}

impl<'a, T: ?Sized> RefPair<'a, T> {
    pub fn new(first: &'a T, second: &'a T) -> Self {
        RefPair { first, second }
    }

    /// Returns a reference to the first element.
    pub fn first(&self) -> &'a T {
        self.first
    }

    /// Returns a reference to the second element.
    pub fn second(&self) -> &'a T {
        self.second
    }
}

impl<'a> RefPair<'a, str> {
    /// Returns the longer string slice.
    pub fn longer(&self) -> &'a str {
        if self.first.len() >= self.second.len() {
            self.first
        } else {
            self.second
        }
    }
}

// ============================================================================
// EXERCISE 4: Trait with Associated Type
// ============================================================================
//
// PROBLEM: Define a trait `Area` with an associated type `Output`. Implement
// it for `Circle` (Output = f64) and `Rectangle` (Output = u32).

/// A geometric shape with an area.
pub trait Area {
    type Output;
    fn area(&self) -> Self::Output;
}

pub struct Circle {
    pub radius: f64,
}

pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Area for Circle {
    type Output = f64;

    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

impl Area for Rectangle {
    type Output = u32;

    fn area(&self) -> u32 {
        self.width * self.height
    }
}

// ============================================================================
// EXERCISE 5: Smart Pointer Tree (Rc / RefCell)
// ============================================================================
//
// PROBLEM: Create a binary tree using Rc<RefCell<Node>> where each node
// has a value and optional left/right children.

use std::cell::RefCell;
use std::rc::Rc;

/// A node in a binary tree.
#[derive(Debug, Default)]
pub struct TreeNode {
    pub value: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    pub fn new(value: i32) -> Self {
        TreeNode {
            value,
            left: None,
            right: None,
        }
    }

    /// Inserts a value into the binary search tree.
    pub fn insert(root: &Option<Rc<RefCell<TreeNode>>>, value: i32) -> Option<Rc<RefCell<TreeNode>>> {
        match root {
            None => Some(Rc::new(RefCell::new(TreeNode::new(value)))),
            Some(node) => {
                let mut node = node.borrow_mut();
                if value <= node.value {
                    node.left = Self::insert(&node.left, value);
                } else {
                    node.right = Self::insert(&node.right, value);
                }
                // Clone the Rc to return (increments strong count).
                drop(node);
                root.clone()
            }
        }
    }

    /// In-order traversal collecting values.
    pub fn inorder(root: &Option<Rc<RefCell<TreeNode>>>) -> Vec<i32> {
        let mut result = Vec::new();
        if let Some(node) = root {
            let node = node.borrow();
            result.extend(Self::inorder(&node.left));
            result.push(node.value);
            result.extend(Self::inorder(&node.right));
        }
        result
    }
}

// ============================================================================
// EXERCISE 6: Thread-Safe Counter (Arc / Mutex)
// ============================================================================
//
// PROBLEM: Create a `ThreadSafeCounter` using Arc<Mutex<u64>> that can be
// shared across threads and safely incremented.

use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub struct ThreadSafeCounter {
    count: Arc<Mutex<u64>>,
}

impl ThreadSafeCounter {
    pub fn new() -> Self {
        ThreadSafeCounter {
            count: Arc::new(Mutex::new(0)),
        }
    }

    /// Increments the counter by 1.
    pub fn increment(&self) {
        let mut count = self.count.lock().unwrap();
        *count += 1;
    }

    /// Returns the current count.
    pub fn get(&self) -> u64 {
        *self.count.lock().unwrap()
    }
}

impl Default for ThreadSafeCounter {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// DEMONSTRATION: Run the solutions in main()
// ============================================================================

fn main() {
    println!("============================================================");
    println!("  INTERMEDIATE: Exercises (run `cargo test` to verify)");
    println!("============================================================");

    // Exercise 1
    let mut nums = vec![3, 1, 4, 1, 5, 9, 2, 6];
    generic_sort(&mut nums);
    println!("  Sorted: {:?}", nums);

    let pair = SortedPair::new("banana", "apple");
    println!("  SortedPair: {:?}", pair);

    // Exercise 2
    let fib: Vec<u64> = Fibonacci::with_max(50).collect();
    println!("  Fibonacci up to 50: {:?}", fib);

    // Exercise 3
    let hello = "Hello";
    let world = "World";
    let ref_pair = RefPair::new(hello, world);
    println!("  Longer: {}", ref_pair.longer());

    // Exercise 4
    let circle = Circle { radius: 3.0 };
    let rect = Rectangle {
        width: 10,
        height: 20,
    };
    println!("  Circle area: {:.2}", circle.area());
    println!("  Rectangle area: {}", rect.area());

    // Exercise 5
    let mut root = None;
    for val in [5, 3, 7, 2, 4, 6, 8] {
        root = TreeNode::insert(&root, val);
    }
    println!("  BST inorder: {:?}", TreeNode::inorder(&root));

    // Exercise 6
    let counter = ThreadSafeCounter::new();
    let mut handles = vec![];
    for _ in 0..10 {
        let c = counter.clone();
        handles.push(std::thread::spawn(move || {
            for _ in 0..100 {
                c.increment();
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("  Thread-safe counter: {}", counter.get());

    println!("\n============================================================");
    println!("  Run `cargo test -p intermediate-exercises` for tests.");
    println!("============================================================");
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    // -----------------------------------------------------------------------
    // Test 1: Generic Sort
    // -----------------------------------------------------------------------
    #[test]
    fn test_generic_sort_numbers() {
        let mut arr = [5, 3, 8, 1, 2];
        generic_sort(&mut arr);
        assert_eq!(arr, [1, 2, 3, 5, 8]);
    }

    #[test]
    fn test_generic_sort_strings() {
        let mut arr = ["banana", "apple", "cherry"];
        generic_sort(&mut arr);
        assert_eq!(arr, ["apple", "banana", "cherry"]);
    }

    #[test]
    fn test_sorted_pair() {
        let p = SortedPair::new(5, 3);
        assert_eq!(*p.first(), 3);
        assert_eq!(*p.second(), 5);
    }

    // -----------------------------------------------------------------------
    // Test 2: Custom Iterator
    // -----------------------------------------------------------------------
    #[test]
    fn test_fibonacci_first_ten() {
        let fib: Vec<u64> = Fibonacci::with_max(100).collect();
        assert_eq!(fib, vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89]);
    }

    #[test]
    fn test_fibonacci_max_bound() {
        let fib: Vec<u64> = Fibonacci::with_max(10).collect();
        assert_eq!(fib, vec![0, 1, 1, 2, 3, 5, 8]);
    }

    // -----------------------------------------------------------------------
    // Test 3: Lifetime-Parameterized Struct
    // -----------------------------------------------------------------------
    #[test]
    fn test_ref_pair_longer() {
        let a = "short";
        let b = "loooooong";
        let pair = RefPair::new(a, b);
        assert_eq!(pair.longer(), "loooooong");
    }

    #[test]
    fn test_ref_pair_equal_length() {
        let a = "same";
        let b = "same";
        let pair = RefPair::new(a, b);
        assert_eq!(pair.longer(), "same");
    }

    // -----------------------------------------------------------------------
    // Test 4: Trait with Associated Type
    // -----------------------------------------------------------------------
    #[test]
    fn test_circle_area() {
        let c = Circle { radius: 1.0 };
        let expected = std::f64::consts::PI;
        assert!((c.area() - expected).abs() < 1e-10);
    }

    #[test]
    fn test_rectangle_area() {
        let r = Rectangle {
            width: 3,
            height: 4,
        };
        assert_eq!(r.area(), 12);
    }

    // -----------------------------------------------------------------------
    // Test 5: Smart Pointer Tree
    // -----------------------------------------------------------------------
    #[test]
    fn test_bst_insert_and_inorder() {
        let mut root = None;
        for val in [5, 3, 7, 2, 4, 6, 8] {
            root = TreeNode::insert(&root, val);
        }
        assert_eq!(TreeNode::inorder(&root), vec![2, 3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn test_bst_empty_inorder() {
        assert_eq!(TreeNode::inorder(&None), Vec::<i32>::new());
    }

    // -----------------------------------------------------------------------
    // Test 6: Thread-Safe Counter
    // -----------------------------------------------------------------------
    #[test]
    fn test_thread_safe_counter() {
        let counter = ThreadSafeCounter::new();
        let mut handles = vec![];

        for _ in 0..10 {
            let c = counter.clone();
            handles.push(std::thread::spawn(move || {
                for _ in 0..100 {
                    c.increment();
                }
            }));
        }

        for h in handles {
            h.join().unwrap();
        }

        assert_eq!(counter.get(), 1000);
    }

    #[test]
    fn test_counter_default_zero() {
        let counter = ThreadSafeCounter::new();
        assert_eq!(counter.get(), 0);
    }
}
