//! # Pattern Matching in Rust
//!
//! Pattern matching is a powerful feature that lets you match values
//! against patterns and destructure data. The main constructs:
//!
//! - `match`: exhaustive pattern matching
//! - `if let`: convenient single-pattern match
//! - `while let`: loop with pattern matching
//! - `let else`: destructure or return/break/panic
//!
//! Patterns can match:
//! - Literals
//! - Multiple alternatives (`|`)
//! - Ranges (`..=`)
//! - Structs, enums, tuples (destructuring)
//! - With guards (additional conditions)
//! - With `@` bindings (bind to name while matching)

use std::fmt;

/// A simple enum for demonstrating pattern matching.
#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColour(u8, u8, u8),
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Message::Quit => write!(f, "Quit"),
            Message::Move { x, y } => write!(f, "Move to ({x}, {y})"),
            Message::Write(text) => write!(f, "Write: {text}"),
            Message::ChangeColour(r, g, b) => write!(f, "Colour RGB({r}, {g}, {b})"),
        }
    }
}

fn main() {
    // ──────────────────────────────────────────────
    // 1. MATCH EXPRESSIONS (EXHAUSTIVENESS)
    // ──────────────────────────────────────────────
    println!("═══ Basic Match ═══");

    let number = 3;

    match number {
        1 => println!("One"),
        2 => println!("Two"),
        3 => println!("Three"),
        _ => println!("Something else"), // Wildcard: matches everything
    }
    // Match must be EXHAUSTIVE: every possible value must be covered.
    // The `_` wildcard handles all remaining cases.

    // ──────────────────────────────────────────────
    // 2. MATCHING LITERALS
    // ──────────────────────────────────────────────
    println!("\n═══ Literal Matching ═══");

    let grade = 'B';

    match grade {
        'A' => println!("Excellent!"),
        'B' => println!("Good"),
        'C' => println!("Average"),
        'D' | 'F' => println!("Need improvement"), // Multiple patterns with `|`
        _ => println!("Invalid grade"),
    }

    // ──────────────────────────────────────────────
    // 3. MATCHING RANGES (..=)
    // ──────────────────────────────────────────────
    println!("\n═══ Range Matching ═══");

    let score = 85;

    match score {
        0..=59 => println!("F"),
        60..=69 => println!("D"),
        70..=79 => println!("C"),
        80..=89 => println!("B"),
        90..=100 => println!("A"),
        _ => println!("Invalid score"),
    }

    // Ranges also work with chars:
    let c = 'e';
    match c {
        'a'..='z' => println!("Lowercase letter"),
        'A'..='Z' => println!("Uppercase letter"),
        '0'..='9' => println!("Digit"),
        _ => println!("Other character"),
    }

    // ──────────────────────────────────────────────
    // 4. DESTRUCTURING STRUCTS, ENUMS, TUPLES
    // ──────────────────────────────────────────────
    println!("\n═══ Destructuring ═══");

    // Destructuring a struct:
    struct Person { name: String, age: u8 }
    let person = Person { name: String::from("Alice"), age: 30 };

    match person {
        Person { name, age: 30 } => println!("{name} is exactly 30"),
        Person { name, age } => println!("{name} is {age} years old"),
    }

    // Destructuring a tuple:
    let point = (3, 5);
    match point {
        (0, 0) => println!("Origin"),
        (0, y) => println!("On y-axis at y={y}"),
        (x, 0) => println!("On x-axis at x={x}"),
        (x, y) => println!("At ({x}, {y})"),
    }

    // Destructuring an enum:
    let msg = Message::Move { x: 10, y: 20 };
    match msg {
        Message::Quit => println!("Quit"),
        Message::Move { x, y } => println!("Moving to ({x}, {y})"),
        Message::Write(text) => println!("Writing: {text}"),
        Message::ChangeColour(r, g, b) => println!("Changing colour to ({r}, {g}, {b})"),
    }

    // ──────────────────────────────────────────────
    // 5. GUARD CLAUSES
    // ──────────────────────────────────────────────
    println!("\n═══ Guard Clauses ═══");

    let number = 7;

    match number {
        n if n % 2 == 0 => println!("{n} is even"),
        n if n % 2 == 1 => println!("{n} is odd"),
        _ => unreachable!(), // All integers are either even or odd
    }

    // Guards with ranges:
    let temperature = 35;
    match temperature {
        t if t < 0 => println!("Freezing"),
        t if t < 20 => println!("Cold"),
        t if t < 30 => println!("Warm"),
        t if t < 40 => println!("Hot"),
        _ => println!("Extreme"),
    }

    // ──────────────────────────────────────────────
    // 6. @ BINDINGS
    // ──────────────────────────────────────────────
    println!("\n═══ @ Bindings ═══");

    // `@` lets you match a value AND bind it to a name.
    match 42 {
        n @ 0..=50 => println!("Small number: {n}"),
        n @ 51..=100 => println!("Medium number: {n}"),
        n => println!("Large number: {n}"),
    }

    // @ with destructuring:
    let msg2 = Message::Write(String::from("hello"));

    match msg2 {
        Message::Write(s @ _) if s.len() > 5 => println!("Long message: {s}"),
        Message::Write(s) => println!("Short message: {s}"),
        other => println!("Other message: {other}"),
    }

    // ──────────────────────────────────────────────
    // 7. IF LET
    // ──────────────────────────────────────────────
    println!("\n═══ if let ═══");

    // Convenient when you only care about ONE pattern.
    let optional = Some(42);

    // Without if let:
    match optional {
        Some(x) => println!("Value: {x}"),
        _ => (),
    }

    // With if let (much cleaner):
    if let Some(x) = optional {
        println!("if let: value is {x}");
    }

    // With else:
    let none: Option<i32> = None;
    if let Some(_x) = none {
        println!("Will not print");
    } else {
        println!("none case handled in else");
    }

    // ──────────────────────────────────────────────
    // 8. WHILE LET
    // ──────────────────────────────────────────────
    println!("\n═══ while let ═══");

    let mut stack = vec![1, 2, 3, 4, 5];

    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!(); // prints: 5 4 3 2 1

    // while let with Option:
    let mut optional_val = Some(0);
    while let Some(i) = optional_val {
        if i > 9 {
            println!("Done at {i}");
            optional_val = None;
        } else {
            print!("{i} ");
            optional_val = Some(i + 1);
        }
    }
    println!();

    // ──────────────────────────────────────────────
    // 9. LET ELSE (Rust 1.65+)
    // ──────────────────────────────────────────────
    println!("\n═══ let else ═══");

    fn try_parse(s: &str) -> Result<i32, std::num::ParseIntError> {
        s.parse::<i32>()
    }

    // let else: destructure OR return/break/panic/diverge.
    fn process_input(input: &str) -> i32 {
        let Ok(num) = try_parse(input) else {
            println!("Invalid input: {input}, returning 0");
            return 0;
        };
        num * 2
    }

    println!("process_input(\"42\"): {}", process_input("42"));
    println!("process_input(\"abc\"): {}", process_input("abc"));

    // ──────────────────────────────────────────────
    // 10. MATCH ERGONOMICS & COMMON PATTERNS
    // ──────────────────────────────────────────────
    println!("\n═══ Match Ergonomics & Common Patterns ═══");

    // Matching on references:
    let value = &Some(42);

    // Rust automatically dereferences in patterns (match ergonomics):
    match value {
        Some(x) => println!("Matched reference: {x}"), // x is &i32
        None => println!("None"),
    }

    // Matching enums with data:
    let results = vec![
        Ok(10),
        Err("error 1"),
        Ok(20),
        Err("error 2"),
    ];

    for result in results {
        match result {
            Ok(v) => print!("{v} "),
            Err(e) => print!("err:{e} "),
        }
    }
    println!();

    // Matching Option with default:
    let opt: Option<i32> = None;
    let val = match opt {
        Some(v) => v,
        None => -1,
    };
    println!("Option default: {val}");

    // ──────────────────────────────────────────────
    // 11. IGNORING VALUES
    // ──────────────────────────────────────────────
    println!("\n═══ Ignoring Values ═══");

    let tuple = (1, 2, 3, 4);

    match tuple {
        (a, _, c, _) => println!("First: {a}, third: {c} (others ignored)"),
    }

    // Ignoring remaining parts of a struct:
    #[derive(Debug)]
    struct Config { host: String, port: u16, debug: bool }
    let cfg = Config { host: String::from("localhost"), port: 8080, debug: true };

    match cfg {
        Config { host, .. } => println!("Host: {host}"),
    }

    // ──────────────────────────────────────────────
    // 12. SUMMARY
    // ──────────────────────────────────────────────
    println!("\n═══ Summary ═══");
    println!("✓ match: exhaustive, covers ALL possibilities");
    println!("✓ Literal patterns: match specific values");
    println!("✓ Range patterns: `0..=10` matches 0 through 10");
    println!("✓ | pattern: `A | B` matches A or B");
    println!("✓ Destructuring: extract fields from structs/enums/tuples");
    println!("✓ Guards: `n if n > 0 => ...` add conditions");
    println!("✓ @ bindings: `n @ 0..=10` bind and match");
    println!("✓ if let: convenient for single pattern");
    println!("✓ while let: loop while pattern matches");
    println!("✓ let else: destructure or diverge (return/break/panic)");
}
