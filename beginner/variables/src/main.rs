//! # Variables and Mutability in Rust
//!
//! This module demonstrates Rust's approach to variables:
//! - Immutability by default
//! - The `mut` keyword for mutable bindings
//! - Shadowing (re-declaring a variable with the same name)
//! - Constants (`const`)
//! - Type annotations and type inference
//! - Scope and ownership of bindings
//! - Naming conventions
//!
//! ## Memory Layout Diagram
//!
//! ```text
//! Stack frame for main():
//! +----------------------------+--------+----------+
//! | Variable                   | Value  | Address  |
//! +----------------------------+--------+----------+
//! | x (i32, immutable)         | 5      | 0x7ffe.. |
//! | y (i32, mutable)           | 10     | 0x7ffe.. |
//! | shadowed: x (first)        | 5      | 0x7ffe.. |
//! | shadowed: x (second, str)  | "hello"| (heap)   |
//! | MAX_POINTS (const, i32)    | 100000 | inlined  |
//! | inner_z (i32, inner scope) | 30     | 0x7ffe.. |
//! +----------------------------+--------+----------+
//! ```

/// A constant declared at module level.
/// Constants are always immutable, must have a type annotation,
/// and are inlined at every use site (no fixed memory address).
const MAX_POINTS: i32 = 100_000;

/// The entry point for the variables demonstration.
fn main() {
    // ──────────────────────────────────────────────
    // 1. IMMUTABLE BINDINGS (default)
    // ──────────────────────────────────────────────
    // Variables in Rust are immutable by default.
    // Once a value is bound to a name, it cannot be changed.
    //
    // Stack layout:
    //   [   x   |  5  ]  <- stored on the stack as an i32 (4 bytes)
    println!("─── Immutable Binding ───");
    let x = 5;
    println!("x = {x}");

    // x = 6; // COMPILE ERROR: cannot assign twice to immutable variable
    // Uncommenting the above line would produce:
    // error[E0384]: cannot assign twice to immutable variable `x`

    // ──────────────────────────────────────────────
    // 2. MUTABLE BINDINGS (mut keyword)
    // ──────────────────────────────────────────────
    // The `mut` keyword makes the binding mutable.
    //
    // Stack:
    //   [   y   |  10  ]  <- same stack location, value can change
    println!("\n─── Mutable Binding ───");
    let mut y = 10;
    println!("y (initial) = {y}");
    y = 20; // OK: y is mutable
    println!("y (after mutation) = {y}");

    // ──────────────────────────────────────────────
    // 3. TYPE ANNOTATIONS
    // ──────────────────────────────────────────────
    // You can explicitly annotate the type after a colon.
    println!("\n─── Type Annotations ───");
    let z: i32 = 42;
    let pi: f64 = 3.14159;
    let greeting: &str = "Hello, Rust!";
    println!("z (i32): {z}");
    println!("pi (f64): {pi}");
    println!("greeting (&str): {greeting}");

    // ──────────────────────────────────────────────
    // 4. TYPE INFERENCE
    // ──────────────────────────────────────────────
    // Rust infers types when not specified.
    println!("\n─── Type Inference ───");
    let inferred_int = 100;        // i32 by default (for integer literals)
    let inferred_float = 3.14;     // f64 by default (for float literals)
    let inferred_bool = true;      // bool
    let inferred_char = 'R';       // char (4 bytes, Unicode scalar)
    println!("inferred_int (i32): {inferred_int}");
    println!("inferred_float (f64): {inferred_float}");
    println!("inferred_bool (bool): {inferred_bool}");
    println!("inferred_char (char): {inferred_char}");

    // Type inference with method calls:
    let vec = vec![1, 2, 3]; // Vec<i32> inferred
    println!("vec: {vec:?}");

    // ──────────────────────────────────────────────
    // 5. SHADOWING
    // ──────────────────────────────────────────────
    // Shadowing lets you re-declare a variable with the same name,
    // creating a new binding that hides the previous one.
    // Unlike `mut`, this creates a *new* variable and can change the type.
    println!("\n─── Shadowing ───");

    let shadowed = "original value";        // type: &str
    println!("shadowed (first): {shadowed}");

    let shadowed = shadowed.len();          // type: usize (shadowed!)
    println!("shadowed (second, length): {shadowed}");

    let shadowed = shadowed + 100;          // type: usize
    println!("shadowed (third, plus 100): {shadowed}");

    // Shadowing with inner scope:
    let outer_var = 42;
    println!("\nouter_var before inner scope: {outer_var}");
    {
        let outer_var = "I'm a different variable in here!";
        println!("outer_var inside inner scope: {outer_var}");
        // The outer `outer_var` (i32) is shadowed inside this block.
    }
    // After the block, the inner binding is dropped; the outer one is visible again.
    println!("outer_var after inner scope: {outer_var}");

    // ──────────────────────────────────────────────
    // 6. CONSTANTS
    // ──────────────────────────────────────────────
    // Constants are always immutable, must have a type annotation,
    // can be declared in any scope, and are inlined at compile time.
    println!("\n─── Constants ───");

    // Use the module-level constant:
    println!("MAX_POINTS = {MAX_POINTS}");

    // Local constant:
    const LOCAL_CONST: u32 = 3_600; // underscores for readability
    println!("LOCAL_CONST = {LOCAL_CONST}");

    // Constants can be computed from const expressions:
    const SECONDS_IN_DAY: u32 = 24 * 60 * 60;
    println!("SECONDS_IN_DAY = {SECONDS_IN_DAY}");

    // ──────────────────────────────────────────────
    // 7. SCOPE AND DROP
    // ──────────────────────────────────────────────
    // Variables exist only within their scope (block `{}`).
    // When they go out of scope, their `drop` is called automatically.
    println!("\n─── Scope ───");

    let heap_string = String::from("I live on the heap");
    println!("heap_string is alive: {heap_string}");
    {
        let inner_string = String::from("I'm temporary");
        println!("inner_string: {inner_string}");
        // inner_string is dropped here ─ the heap memory is freed.
    }
    println!("heap_string still alive: {heap_string}");
    // heap_string is dropped at the end of main.

    // ──────────────────────────────────────────────
    // 8. NAMING CONVENTIONS
    // ──────────────────────────────────────────────
    println!("\n─── Naming Conventions ───");
    // - Variables: snake_case  (e.g., `my_variable`)
    // - Constants: SCREAMING_SNAKE_CASE  (e.g., `MAX_VALUE`)
    // - Types:     PascalCase  (e.g., `MyStruct`)
    // - Functions: snake_case  (e.g., `my_function()`)

    let snake_case_variable = "correct";
    const SCREAMING_SNAKE_CONST: &str = "correct";
    println!("Variable: {snake_case_variable}");
    println!("Constant: {SCREAMING_SNAKE_CONST}");

    // ──────────────────────────────────────────────
    // 9. DESTRUCTURING ASSIGNMENT
    // ──────────────────────────────────────────────
    println!("\n─── Destructuring ───");
    let (a, b, c) = (1, 2, 3);
    println!("Destructured tuple: a={a}, b={b}, c={c}");

    // ──────────────────────────────────────────────
    // 10. MULTIPLE VARIABLES, UNUSED VARIABLES
    // ──────────────────────────────────────────────
    println!("\n─── Misc Patterns ───");
    let _unused = "prefixed with underscore to suppress warning";
    let _ = "totally discarded";

    // Multiple let in one statement (though this is just a tuple pattern):
    let (x2, y2) = (10, 20);
    println!("x2={x2}, y2={y2}");

    // ──────────────────────────────────────────────
    // SUMMARY
    // ──────────────────────────────────────────────
    println!("\n─── Summary ───");
    println!("✓ Immutable by default: `let x = 5;`");
    println!("✓ Mutable with `mut`: `let mut y = 10;`");
    println!("✓ Shadowing re-binds: `let x = x + 1;` (can change type)");
    println!("✓ Constants: `const MAX: i32 = 100;` (inlined, type required)");
    println!("✓ Type inference: Rust deduces types automatically");
    println!("✓ Scope: variables live until end of their block");
    println!("✓ Naming: snake_case for variables, SCREAMING_CASE for constants");
}
