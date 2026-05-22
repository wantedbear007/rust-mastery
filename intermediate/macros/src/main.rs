// ============================================================================
// INTERMEDIATE: Declarative Macros (macro_rules!)
// ============================================================================
//
// Macros are compile-time code generation. macro_rules! (also called
// "declarative macros" or "macros by example") use pattern matching on
// the token tree to generate Rust code.
//
// Capture types (metavariables):
//   expr  → an expression
//   ty    → a type
//   ident → an identifier
//   literal → a literal (e.g., 42, "hello")
//   tt    → a token tree (any single token or group)
//   pat   → a pattern (for match arms)
//   stmt  → a statement
//   block → a block (e.g., { ... })
//   path  → a path (e.g., std::collections::HashMap)
//   meta  → a meta-item (e.g., #[cfg(...)])
//
// Repetition patterns:
//   $($x:expr),*   → zero or more, separated by commas
//   $($x:expr),+   → one or more, separated by commas
//   $($x:expr);*   → zero or more, separated by semicolons
// ============================================================================

use std::collections::HashMap;

// ============================================================================
// 1. SIMPLIFIED vec! MACRO
// ============================================================================

/// A simplified version of the built-in `vec!`.
///
/// Captures: zero or more expressions separated by commas.
/// Creates a Vec from the given elements.
#[macro_export]
macro_rules! my_vec {
    // Base case: no arguments → empty Vec
    () => {
        Vec::new()
    };
    // Single element: vec![x]
    ($elem:expr) => {{
        let mut v = Vec::new();
        v.push($elem);
        v
    }};
    // Multiple elements: vec![x, y, z, ...]
    ($($elem:expr),+ $(,)?) => {{
        // The repetition $($elem),+ matches one or more comma-separated exprs.
        // $(,)? allows an optional trailing comma.
        let mut v = Vec::new();
        $(
            v.push($elem);
        )+
        v
    }};
}

pub fn my_vec_demo() {
    println!("=== 1. Custom my_vec! Macro ===");

    let empty: Vec<i32> = my_vec![];
    println!("  my_vec![]: {:?}", empty);

    let single = my_vec![42];
    println!("  my_vec![42]: {:?}", single);

    let multiple = my_vec![1, 2, 3, 4, 5];
    println!("  my_vec![1, 2, 3, 4, 5]: {:?}", multiple);

    let trailing = my_vec![10, 20, 30,];
    println!("  my_vec![10, 20, 30,]: {:?}", trailing);
}

// ============================================================================
// 2. hashmap! MACRO
// ============================================================================

/// Creates a HashMap from key-value pairs.
///
/// Syntax: hashmap! { "key1" => value1, "key2" => value2 }
/// Uses `expr` captures for both keys and values.
#[macro_export]
macro_rules! hashmap {
    // Empty: hashmap!{}
    () => {
        ::std::collections::HashMap::new()
    };
    // One or more key => value pairs.
    // $($key:expr => $val:expr),* matches: "a" => 1, "b" => 2
    ($($key:expr => $val:expr),* $(,)?) => {{
        let mut map = ::std::collections::HashMap::new();
        $(
            map.insert($key, $val);
        )*
        map
    }};
}

pub fn hashmap_demo() {
    println!("\n=== 2. Custom hashmap! Macro ===");

    let empty: HashMap<String, i32> = hashmap! {};
    println!("  hashmap!{{}}: {:?}", empty);

    let scores = hashmap! {
        "Alice" => 95,
        "Bob" => 82,
        "Carol" => 73,
    };
    println!("  hashmap!{{\"Alice\" => 95, ...}}: {:?}", scores);
}

// ============================================================================
// 3. DEBUG HELPER MACRO
// ============================================================================

/// A debug helper that prints an expression and its value.
///
/// This is similar to `dbg!` but with a different format.
#[macro_export]
macro_rules! trace {
    // Single expression: trace!(x)
    ($val:expr) => {{
        // stringify!($val) gives the source code text of the expression.
        let val = $val;
        eprintln!("  [{}:{}] {} = {:#?}",
            file!(), line!(), stringify!($val), &val);
        val
    }};
    // Multiple expressions: trace!(x, y, z)
    ($($val:expr),+ $(,)?) => {{
        $(
            trace!($val);
        )+
    }};
}

pub fn trace_demo() {
    println!("\n=== 3. Custom trace! Macro ===");

    let x = 42;
    let y = String::from("hello");
    let z = vec![1, 2, 3];

    // trace! prints to stderr and returns the value.
    let _ = trace!(x);
    let _ = trace!(y);
    let _ = trace!(z);

    // Multiple at once:
    let a = 10;
    let b = 20;
    trace!(a, b);
}

// ============================================================================
// 4. BUILT-IN MACROS
// ============================================================================

pub fn builtin_macros_demo() {
    println!("\n=== 4. Built-in Macros ===");

    // println! — format to stdout.
    println!("  println!(\"Hello, {{}}!\", \"macros\")");

    // vec! — creates a Vec.
    let v = vec![1, 2, 3];
    println!("  vec![1, 2, 3] = {:?}", v);

    // assert! — panics if condition is false (debug builds).
    assert!(v.len() == 3);
    println!("  assert!(v.len() == 3) — passed");

    // assert_eq! — panics if values are not equal.
    assert_eq!(v[0], 1);
    println!("  assert_eq!(v[0], 1) — passed");

    // dbg! — prints expression and value, returns the value.
    let result = dbg!(v.len() * 2);
    println!("  dbg! returned: {}", result);

    // stringify! — converts tokens to string.
    let s = stringify!(x + y * z);
    println!("  stringify!(x + y * z) = \"{}\"", s);

    // concat! — concatenates string literals.
    let concatenated = concat!("Hello", ", ", "World", "!");
    println!("  concat! = \"{}\"", concatenated);

    // file! and line! — source location.
    println!("  file!() = \"{}\" at line {}", file!(), line!());

    // column! — column number.
    println!("  column!() = {}", column!());

    // compile_error! — produces a compile-time error.
    // Uncommenting the next line would cause a compilation error:
    // compile_error!("This is a deliberate error message");
    println!("  compile_error! — causes deliberate compilation error if used");

    // cfg! — checks configuration at compile time.
    if cfg!(target_os = "macos") {
        println!("  cfg!(target_os = \"macos\") → true");
    } else if cfg!(target_os = "linux") {
        println!("  cfg!(target_os = \"linux\") → true");
    }

    // env! — reads an environment variable at compile time.
    let rust_version = env!("CARGO_PKG_RUST_VERSION", "unknown");
    println!("  env!(\"CARGO_PKG_RUST_VERSION\") = \"{}\"", rust_version);
}

// ============================================================================
// 5. MACRO WITH DIFFERENT CAPTURE TYPES
// ============================================================================

/// A macro demonstrating various capture types.
#[macro_export]
macro_rules! demonstrate_captures {
    // Capturing a type (ty)
    (type $t:ty) => {
        println!("  Captured type: {}", stringify!($t));
        let _: $t = unsafe { std::mem::zeroed() }; // just for demonstration
    };
    // Capturing an identifier (ident)
    (ident $name:ident = $val:expr) => {
        let $name = $val;
        println!("  Created ident `{}` with value {}", stringify!($name), $name);
    };
    // Capturing a literal (literal)
    (literal $lit:literal) => {
        println!("  Captured literal: {}", stringify!($lit));
    };
    // Capturing a pattern (pat)
    (match $val:expr, pattern $pat:pat => $result:expr) => {
        let result = match $val {
            $pat => $result,
            _ => "no match",
        };
        println!("  Match pattern: {}", result);
    };
}

pub fn capture_types_demo() {
    println!("\n=== 5. Different Capture Types ===");

    demonstrate_captures!(type u32);
    demonstrate_captures!(ident my_var = 100);
    demonstrate_captures!(literal 42);
    demonstrate_captures!(literal "hello");
    demonstrate_captures!(literal 3.14);
    demonstrate_captures!(match 42, pattern 42 => "matched forty-two");
}

// ============================================================================
// 6. REPETITION PATTERNS
// ============================================================================

/// Builds a formatted string from key=value pairs.
#[macro_export]
macro_rules! build_query {
    // Base: empty
    () => { String::new() };
    // One or more key = value pairs
    ($($key:ident = $val:expr),+ $(,)?) => {{
        let mut parts: Vec<String> = Vec::new();
        $(
            parts.push(format!("{}={}", stringify!($key), $val));
        )+
        parts.join("&")
    }};
}

pub fn repetition_demo() {
    println!("\n=== 6. Repetition Patterns ===");

    let query = build_query! {
        name = "Rust",
        version = 2024,
        stable = true,
    };
    println!("  Query string: \"{}\"", query);
}

// ============================================================================
// 7. COMMON PITFALLS
// ============================================================================

pub fn pitfalls_demo() {
    println!("\n=== 7. Common Pitfalls ===");

    // PITFALL 1: Hygiene — macros cannot access local variables from the
    // calling scope unless explicitly passed.
    //
    // let x = 10;
    // macro_rules! bad_macro {
    //     () => { x }; // ERROR: x is not in scope here
    // }
    // This is actually by design — it prevents accidental capture.

    // PITFALL 2: Multiple matches — the first matching arm is used.
    // Order matters in macro_rules! arms.

    // PITFALL 3: Unexpected tokens — macro_rules! is token-based, not
    // type-aware. It doesn't know if something is a valid expression.
    //
    // macro_rules! square {
    //     ($x:expr) => { $x * $x };
    // }
    // square!(2 + 3) → expands to (2 + 3) * (2 + 3) = 25
    // But what the user likely wanted was square!(5) or (2+3)*(2+3).

    // PITFALL 4: Macro in expression position — must produce an expression.
    // Use {{ }} to wrap multi-statement expansions so they form a block
    // expression.

    // PITFALL 5: Recursion — macros can recurse, but have a recursion
    // limit (default 128). Use #[recursion_limit = "256"] to increase.

    println!("  Hygiene: macros cannot access caller's scope");
    println!("  Order: first matching arm wins");
    println!("  Tokens: macros match tokens, not types");
    println!("  Blocks: use {{ }} for multi-statement expansions");
    println!("  Recursion: default limit = 128 expansions");
}

// ============================================================================
// 8. ADVANCED: Creating a BTreeMap macro (sorted keys)
// ============================================================================

#[macro_export]
macro_rules! btreemap {
    () => {
        ::std::collections::BTreeMap::new()
    };
    ($($key:expr => $val:expr),* $(,)?) => {{
        let mut map = ::std::collections::BTreeMap::new();
        $(
            map.insert($key, $val);
        )*
        map
    }};
}

pub fn btreemap_demo() {
    println!("\n=== 8. Custom btreemap! Macro ===");

    let map = btreemap! {
        "z" => 26,
        "a" => 1,
        "m" => 13,
    };
    println!("  BTreeMap (sorted keys): {:?}", map);
}

// ============================================================================
// 9. RECURSIVE MACRO: compute! using repeated application
// ============================================================================

#[macro_export]
macro_rules! compute {
    // Base case: single expression
    ($x:expr) => { $x };
    // Recursive: $x + $y
    ($x:expr, +, $($rest:tt)*) => {
        $x + compute!($($rest)*)
    };
    // Recursive: $x * $y
    ($x:expr, *, $($rest:tt)*) => {
        $x * compute!($($rest)*)
    };
}

pub fn recursive_demo() {
    println!("\n=== 9. Recursive Macro ===");

    let result = compute!(1, +, 2, +, 3);
    println!("  compute!(1, +, 2, +, 3) = {}", result);

    let result = compute!(2, *, 3, +, 4);
    println!("  compute!(2, *, 3, +, 4) = {}", result);
}

// ============================================================================
// MAIN
// ============================================================================

fn main() {
    println!("============================================================");
    println!("  INTERMEDIATE: Declarative Macros (macro_rules!)");
    println!("============================================================");

    my_vec_demo();
    hashmap_demo();
    trace_demo();
    builtin_macros_demo();
    capture_types_demo();
    repetition_demo();
    pitfalls_demo();
    btreemap_demo();
    recursive_demo();

    println!("\n============================================================");
    println!("  All macro demonstrations completed.");
    println!("============================================================");
}
