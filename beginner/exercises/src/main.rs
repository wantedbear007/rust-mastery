//! # Beginner Exercises
//!
//! A collection of 8 exercises covering the core Rust concepts.
//! Each exercise has:
//! 1. A problem description
//! 2. Tests that verify the solution
//! 3. A working solution
//!
//! Run with: `cargo run -p beginner-exercises`

use std::collections::HashMap;

fn main() {
    println!("═══ Beginner Rust Exercises ═══\n");

    // Exercise 1
    println!("─── Exercise 1: Fibonacci ───");
    for n in 0..=10 {
        println!("fib({n}) = {}", fibonacci(n));
    }

    // Exercise 2
    println!("\n─── Exercise 2: String Reversal ───");
    let tests = vec!["hello", "Rust", "racecar", ""];
    for s in &tests {
        println!("reverse(\"{s}\") = \"{}\"", reverse_string(s));
    }

    // Exercise 3
    println!("\n─── Exercise 3: Find Max ───");
    let lists: Vec<Vec<i32>> = vec![
        vec![3, 1, 4, 1, 5, 9, 2, 6],
        vec![-5, -2, -10, -1],
        vec![],
        vec![42],
    ];
    for list in &lists {
        match find_max(list) {
            Some(max) => println!("max({list:?}) = {max}"),
            None => println!("max({list:?}) = None (empty list)"),
        }
    }

    // Exercise 4
    println!("\n─── Exercise 4: Rectangle ───");
    let rect = Rectangle::new(3.0, 4.0);
    println!("Rectangle: {rect}");
    println!("  area: {:.2}", rect.area());
    println!("  perimeter: {:.2}", rect.perimeter());
    println!("  is_square: {}", rect.is_square());

    let square = Rectangle::square(5.0);
    println!("Square: {square}");
    println!("  area: {:.2}", square.area());
    println!("  is_square: {}", square.is_square());

    // Exercise 5
    println!("\n─── Exercise 5: Safe Division ───");
    let pairs = [(10.0, 2.0), (10.0, 0.0), (0.0, 5.0)];
    for (a, b) in &pairs {
        match safe_divide(*a, *b) {
            Some(result) => println!("{a} / {b} = {result}"),
            None => println!("{a} / {b} = undefined (division by zero)"),
        }
    }

    // Exercise 6
    println!("\n─── Exercise 6: Parse User Input ───");
    let inputs = vec!["42", "abc", "0", "-5", "3.14"];
    for input in &inputs {
        match parse_and_double(input) {
            Ok(result) => println!("parse_and_double(\"{input}\") = {result}"),
            Err(e) => println!("parse_and_double(\"{input}\") = Error: {e}"),
        }
    }

    // Exercise 7
    println!("\n─── Exercise 7: Word Count ───");
    let texts = vec![
        "the cat in the hat",
        "hello world hello",
        "",
    ];
    for text in &texts {
        let counts = word_count(text);
        println!("word_count(\"{text}\") = {counts:?}");
    }

    // Exercise 8
    println!("\n─── Exercise 8: Traffic Light ───");
    let lights = vec![
        TrafficLight::Red,
        TrafficLight::Yellow,
        TrafficLight::Green,
    ];
    for light in &lights {
        println!("{light} -> {}", light.action());
    }

    // Run the tests
    println!("\n═══ Running Tests ═══");
    test_fibonacci();
    test_reverse_string();
    test_find_max();
    test_rectangle();
    test_safe_divide();
    test_parse_and_double();
    test_word_count();
    test_traffic_light();
    println!("\n✓ All tests passed!");
}

// ══════════════════════════════════════════════
// Exercise 1: Fibonacci Sequence
// ══════════════════════════════════════════════

/// Compute the nth Fibonacci number.
///
/// Problem: Implement a function that returns the nth Fibonacci number.
/// fib(0) = 0, fib(1) = 1, fib(n) = fib(n-1) + fib(n-2)
///
/// Concepts: variables, loops/recursion, integers
fn fibonacci(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => {
            let mut a = 0;
            let mut b = 1;
            for _ in 2..=n {
                let next = a + b;
                a = b;
                b = next;
            }
            b
        }
    }
}

fn test_fibonacci() {
    assert_eq!(fibonacci(0), 0);
    assert_eq!(fibonacci(1), 1);
    assert_eq!(fibonacci(2), 1);
    assert_eq!(fibonacci(5), 5);
    assert_eq!(fibonacci(10), 55);
    assert_eq!(fibonacci(20), 6765);
    println!("  ✓ fibonacci tests passed");
}

// ══════════════════════════════════════════════
// Exercise 2: String Reversal
// ══════════════════════════════════════════════

/// Reverse a string.
///
/// Problem: Write a function that takes a string slice and returns
/// a new owned String with the characters in reverse order.
///
/// Concepts: ownership, strings, iterators
fn reverse_string(s: &str) -> String {
    s.chars().rev().collect()
}

fn test_reverse_string() {
    assert_eq!(reverse_string("hello"), "olleh");
    assert_eq!(reverse_string("Rust"), "tsuR");
    assert_eq!(reverse_string("racecar"), "racecar");
    assert_eq!(reverse_string(""), "");
    assert_eq!(reverse_string("a"), "a");
    println!("  ✓ reverse_string tests passed");
}

// ══════════════════════════════════════════════
// Exercise 3: Find Max in List
// ══════════════════════════════════════════════

/// Find the maximum value in a slice of i32.
///
/// Problem: Return the largest element, or None if the slice is empty.
///
/// Concepts: ownership, borrowing, slices, Option<T>
fn find_max(numbers: &[i32]) -> Option<i32> {
    numbers.iter().copied().max()
}

fn test_find_max() {
    assert_eq!(find_max(&[3, 1, 4, 1, 5, 9, 2, 6]), Some(9));
    assert_eq!(find_max(&[-5, -2, -10, -1]), Some(-1));
    assert_eq!(find_max(&[42]), Some(42));
    assert_eq!(find_max(&[]), None);
    assert_eq!(find_max(&[1, 1, 1]), Some(1));
    println!("  ✓ find_max tests passed");
}

// ══════════════════════════════════════════════
// Exercise 4: Custom Struct with Methods
// ══════════════════════════════════════════════

/// A Rectangle with width and height.
///
/// Problem: Create a Rectangle struct with methods:
/// - area() -> f64
/// - perimeter() -> f64
/// - is_square() -> bool
/// - Associated function square(size) -> Rectangle
///
/// Concepts: structs, methods, associated functions
struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    fn new(width: f64, height: f64) -> Self {
        Rectangle { width, height }
    }

    fn square(size: f64) -> Self {
        Rectangle { width: size, height: size }
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }

    fn is_square(&self) -> bool {
        (self.width - self.height).abs() < f64::EPSILON
    }
}

impl std::fmt::Display for Rectangle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Rectangle({:.1}×{:.1})", self.width, self.height)
    }
}

fn test_rectangle() {
    let r = Rectangle::new(3.0, 4.0);
    assert!((r.area() - 12.0).abs() < 1e-10);
    assert!((r.perimeter() - 14.0).abs() < 1e-10);
    assert!(!r.is_square());

    let s = Rectangle::square(5.0);
    assert!((s.area() - 25.0).abs() < 1e-10);
    assert!((s.perimeter() - 20.0).abs() < 1e-10);
    assert!(s.is_square());
    println!("  ✓ Rectangle tests passed");
}

// ══════════════════════════════════════════════
// Exercise 5: Option Combinators (Safe Division)
// ══════════════════════════════════════════════

/// Safely divide two numbers, returning None if divisor is zero.
///
/// Problem: Implement safe division. Return None when b is 0,
/// otherwise return Some(a / b).
///
/// Concepts: Option<T>, pattern matching
fn safe_divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

fn test_safe_divide() {
    assert!((safe_divide(10.0, 2.0).unwrap() - 5.0).abs() < 1e-10);
    assert!(safe_divide(10.0, 0.0).is_none());
    assert!((safe_divide(0.0, 5.0).unwrap()).abs() < 1e-10);
    assert!((safe_divide(-10.0, 2.0).unwrap() + 5.0).abs() < 1e-10);
    println!("  ✓ safe_divide tests passed");
}

// ══════════════════════════════════════════════
// Exercise 6: Result Handling (Parse User Input)
// ══════════════════════════════════════════════

/// Parse a string to i32 and double it.
///
/// Problem: Parse a string as an i32, double the value, and return
/// it. Return an appropriate error message on failure.
///
/// Concepts: Result<T, E>, error handling, parse
fn parse_and_double(input: &str) -> Result<i32, String> {
    input
        .parse::<i32>()
        .map(|n| n * 2)
        .map_err(|e| format!("Invalid integer '{input}': {e}"))
}

fn test_parse_and_double() {
    assert_eq!(parse_and_double("42"), Ok(84));
    assert_eq!(parse_and_double("0"), Ok(0));
    assert_eq!(parse_and_double("-5"), Ok(-10));
    assert!(parse_and_double("abc").is_err());
    assert!(parse_and_double("3.14").is_err());
    assert!(parse_and_double("").is_err());
    println!("  ✓ parse_and_double tests passed");
}

// ══════════════════════════════════════════════
// Exercise 7: HashMap Word Count
// ══════════════════════════════════════════════

/// Count word frequencies in a string.
///
/// Problem: Count how many times each word appears. Words are
/// separated by whitespace. Return a HashMap<String, u32>.
///
/// Concepts: HashMap, Entry API, iterators, strings
fn word_count(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

fn test_word_count() {
    let counts = word_count("the cat in the hat");
    assert_eq!(counts.get("the"), Some(&2));
    assert_eq!(counts.get("cat"), Some(&1));
    assert_eq!(counts.get("hat"), Some(&1));
    assert_eq!(counts.get("dog"), None);

    let empty = word_count("");
    assert!(empty.is_empty());

    let hello = word_count("hello world hello");
    assert_eq!(hello.get("hello"), Some(&2));
    assert_eq!(hello.get("world"), Some(&1));
    println!("  ✓ word_count tests passed");
}

// ══════════════════════════════════════════════
// Exercise 8: Pattern Matching on Enums
// ══════════════════════════════════════════════

/// A traffic light enum.
///
/// Problem: Define a TrafficLight enum with Red, Yellow, Green
/// variants. Implement an action() method that returns what to do:
/// - Red: "Stop"
/// - Yellow: "Caution"
/// - Green: "Go"
///
/// Concepts: enums, pattern matching, methods on enums
enum TrafficLight {
    Red,
    Yellow,
    Green,
}

impl TrafficLight {
    fn action(&self) -> &'static str {
        match self {
            TrafficLight::Red => "Stop",
            TrafficLight::Yellow => "Caution",
            TrafficLight::Green => "Go",
        }
    }
}

impl std::fmt::Display for TrafficLight {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TrafficLight::Red => write!(f, "🔴 Red"),
            TrafficLight::Yellow => write!(f, "🟡 Yellow"),
            TrafficLight::Green => write!(f, "🟢 Green"),
        }
    }
}

fn test_traffic_light() {
    assert_eq!(TrafficLight::Red.action(), "Stop");
    assert_eq!(TrafficLight::Yellow.action(), "Caution");
    assert_eq!(TrafficLight::Green.action(), "Go");
    println!("  ✓ TrafficLight tests passed");
}
