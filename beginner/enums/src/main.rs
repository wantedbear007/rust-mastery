//! # Enums in Rust
//!
//! Enums (enumerations) allow you to define a type by enumerating its
//! possible **variants**. Each variant can optionally carry data.
//!
//! ## Memory Layout of an Option-like enum:
//!
//! ```text
//! enum Option<i32> {
//!     None,       // discriminant = 0
//!     Some(i32),  // discriminant = 1, payload = i32
//! }
//!
//! Memory layout (with niche optimization):
//! +--------+--------+
//! | tag?   | value  |
//! +--------+--------+
//!
//! For Option<&T>, None is represented as a null pointer (niche).
//! For Option<i32>, a separate discriminant byte is used.
//!
//! Option<bool> is especially optimized:
//! Some(true)  = 0x01
//! Some(false) = 0x00
//! None        = 0x02
//! (uses invalid bool values as niche)
//! ```

use std::fmt;

/// A custom enum representing different shapes.
#[derive(Debug)]
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

/// A simple enum for representing the state of a network request.
#[derive(Debug)]
enum RequestStatus {
    Pending,
    Success(String),
    Failed { code: u32, message: String },
}

/// Enum for days of the week (C-style enum).
#[derive(Debug, Clone, Copy)]
enum DayOfWeek {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl DayOfWeek {
    fn is_weekend(&self) -> bool {
        matches!(self, DayOfWeek::Saturday | DayOfWeek::Sunday)
    }
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rectangle { width, height } => width * height,
            Shape::Triangle { base, height } => 0.5 * base * height,
        }
    }

    fn description(&self) -> String {
        match self {
            Shape::Circle { radius } => format!("Circle (r={radius:.1})"),
            Shape::Rectangle { width, height } => {
                format!("Rectangle ({width:.1}×{height:.1})")
            }
            Shape::Triangle { base, height } => {
                format!("Triangle (base={base:.1}, h={height:.1})")
            }
        }
    }
}

/// Display trait for Shape.
impl fmt::Display for Shape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.description())
    }
}

fn main() {
    // ──────────────────────────────────────────────
    // 1. DEFINING AND USING ENUMS
    // ──────────────────────────────────────────────
    println!("═══ Custom Enums ═══");

    let circle = Shape::Circle { radius: 5.0 };
    let rect = Shape::Rectangle { width: 4.0, height: 6.0 };
    let tri = Shape::Triangle { base: 3.0, height: 8.0 };

    println!("{circle}: area = {:.2}", circle.area());
    println!("{rect}: area = {:.2}", rect.area());
    println!("{tri}: area = {:.2}", tri.area());

    // ──────────────────────────────────────────────
    // 2. DATA-CARRYING VARIANTS
    // ──────────────────────────────────────────────
    println!("\n═══ Data-Carrying Variants ═══");

    let pending = RequestStatus::Pending;
    let success = RequestStatus::Success(String::from("Data loaded"));
    let failed = RequestStatus::Failed {
        code: 404,
        message: String::from("Not found"),
    };

    println!("Pending: {pending:?}");
    println!("Success: {success:?}");
    println!("Failed: {failed:?}");

    // ──────────────────────────────────────────────
    // 3. Option<T> WITH REAL EXAMPLES
    // ──────────────────────────────────────────────
    println!("\n═══ Option<T> ═══");

    fn find_user(id: u32) -> Option<String> {
        match id {
            1 => Some(String::from("Alice")),
            2 => Some(String::from("Bob")),
            _ => None,
        }
    }

    println!("User 1: {:?}", find_user(1));
    println!("User 99: {:?}", find_user(99));

    // Option combinators:
    let name = find_user(1);
    let greeting = name.map(|n| format!("Hello, {n}!"));
    println!("Mapped: {greeting:?}");

    let name2 = find_user(99);
    println!("or_else: {:?}", name2.or_else(|| Some(String::from("Guest"))));

    let name3 = find_user(1);
    println!("and_then: {:?}", name3.and_then(|_| Some(42)));

    let name4 = find_user(1);
    println!("unwrap_or: {}", name4.unwrap_or(String::from("default")));

    let name5 = find_user(99);
    println!("unwrap_or_else: {}", name5.unwrap_or_else(|| String::from("fallback")));

    // take and replace:
    let mut opt = Some(String::from("hello"));
    let taken = opt.take();
    println!("After take: opt={opt:?}, taken={taken:?}");

    let mut opt2 = Some(String::from("old"));
    let old = opt2.replace(String::from("new"));
    println!("After replace: opt={opt2:?}, old={old:?}");

    // ──────────────────────────────────────────────
    // 4. Result<T, E> WITH REAL EXAMPLES
    // ──────────────────────────────────────────────
    println!("\n═══ Result<T, E> ═══");

    fn divide(a: f64, b: f64) -> Result<f64, String> {
        if b == 0.0 {
            Err(String::from("division by zero"))
        } else {
            Ok(a / b)
        }
    }

    println!("10 / 2: {:?}", divide(10.0, 2.0));
    println!("10 / 0: {:?}", divide(10.0, 0.0));

    // Result combinators:
    let res = divide(10.0, 2.0);
    println!("map: {:?}", res.map(|v| v * 2.0));

    let res2 = divide(10.0, 0.0);
    println!("map_err: {:?}", res2.map_err(|e| format!("error: {e}")));

    let res3 = divide(10.0, 2.0);
    println!("and_then: {:?}", res3.and_then(|v| divide(v, 2.0)));

    let res4 = divide(10.0, 0.0);
    println!("or_else: {:?}", res4.or_else(|e| {
        println!("Fallback due to: {e}");
        Ok::<f64, String>(0.0)
    }));

    // unwrap and expect (use sparingly in real code):
    let res5 = divide(10.0, 2.0);
    println!("unwrap: {}", res5.unwrap());

    // let res6 = divide(10.0, 0.0);
    // println!("unwrap: {}", res6.unwrap()); // PANICS!

    let res7 = divide(10.0, 2.0);
    println!("expect: {}", res7.expect("this should never fail"));

    // ──────────────────────────────────────────────
    // 5. METHODS ON ENUMS
    // ──────────────────────────────────────────────
    println!("\n═══ Methods on Enums ═══");

    let today = DayOfWeek::Wednesday;
    let weekend = DayOfWeek::Saturday;

    println!("{today:?} is weekend? {}", today.is_weekend());
    println!("{weekend:?} is weekend? {}", weekend.is_weekend());

    // ──────────────────────────────────────────────
    // 6. NICHE OPTIMIZATION DEMONSTRATION
    // ──────────────────────────────────────────────
    println!("\n═══ Memory Layout & Niche Optimization ═══");

    println!("Size of Option<i32>:     {} bytes", std::mem::size_of::<Option<i32>>());
    println!("Size of i32:             {} bytes", std::mem::size_of::<i32>());
    println!("Size of Option<&i32>:    {} bytes", std::mem::size_of::<Option<&i32>>());
    println!("Size of &i32:            {} bytes", std::mem::size_of::<&i32>());
    println!("Size of Option<bool>:    {} bytes", std::mem::size_of::<Option<bool>>());
    println!("Size of bool:            {} bytes", std::mem::size_of::<bool>());
    println!("Size of Option<String>:  {} bytes", std::mem::size_of::<Option<String>>());
    println!("Size of String:          {} bytes", std::mem::size_of::<String>());

    // The niche optimization means Option<&T> is the same size as &T
    // because None uses the null pointer value (which is invalid for &T).

    // ──────────────────────────────────────────────
    // 7. WHEN TO USE Option vs Result
    // ──────────────────────────────────────────────
    println!("\n═══ Option vs Result ═══");
    println!("Option<T>: use when a value may be ABSENT (no error info needed)");
    println!("  - find_user(id) -> Option<String>");
    println!("  - .get() on collections");
    println!("  - .first() / .last() on slices");
    println!();
    println!("Result<T, E>: use when an operation may FAIL (with error info)");
    println!("  - divide(a, b) -> Result<f64, String>");
    println!("  - File I/O, network requests");
    println!("  - Parsing (e.g., .parse::<i32>())");

    // ──────────────────────────────────────────────
    // 8. MATCHING ON ENUMS
    // ──────────────────────────────────────────────
    println!("\n═══ Matching on Enums ═══");

    let status = RequestStatus::Success(String::from("OK"));
    match status {
        RequestStatus::Pending => println!("Still waiting..."),
        RequestStatus::Success(msg) => println!("Success: {msg}"),
        RequestStatus::Failed { code, message } => {
            println!("Error {code}: {message}");
        }
    }

    // ──────────────────────────────────────────────
    // 9. C-STYLE ENUM VARIANTS
    // ──────────────────────────────────────────────
    println!("\n═══ C-Style Enums ═══");

    #[derive(Debug)]
    enum HttpStatus {
        Ok = 200,
        NotFound = 404,
        InternalServerError = 500,
    }

    let ok = HttpStatus::Ok;
    println!("HttpStatus::Ok as integer: {}", ok as u16);

    // ──────────────────────────────────────────────
    // 10. SUMMARY
    // ──────────────────────────────────────────────
    println!("\n═══ Summary ═══");
    println!("✓ Enums enumerate possible values (variants)");
    println!("✓ Variants can carry data (like structs/tuples)");
    println!("✓ Option<T>: value or absent (None)");
    println!("✓ Result<T, E>: value or error");
    println!("✓ Enums can have methods via impl blocks");
    println!("✓ Niche optimization: Option<&T> = size of &T");
    println!("✓ Option: absence, Result: fallibility");
    println!("✓ Combinators: map, and_then, unwrap_or, take, replace");
}
