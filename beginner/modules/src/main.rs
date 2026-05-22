//! # Rust Module System (Binary Crate)
//!
//! This binary demonstrates using the `beginner-modules` library crate.
//! It shows how to import and use items from different modules.

use beginner_modules::{greetings, math, utils};

/// Re-naming an import with `as`.
use math::operations as ops;

/// Nested import path (multiple items from one module).
use math::{add, subtract};

fn main() {
    println!("═══ Rust Module System ═══");
    println!();

    // ──────────────────────────────────────────────
    // 1. USING A PUBLIC MODULE FUNCTION
    // ──────────────────────────────────────────────
    println!("─── greetings::hello ───");
    let greeting = greetings::hello("Alice");
    println!("  {greeting}");

    // ──────────────────────────────────────────────
    // 2. USING RE-EXPORTS
    // ──────────────────────────────────────────────
    println!("\n─── Re-exports ───");
    // `hello` and `add` are re-exported from lib.rs
    let greeting2 = beginner_modules::hello("Bob");
    println!("  Re-exported hello: {greeting2}");

    let sum = beginner_modules::add(10, 20);
    println!("  Re-exported add: 10 + 20 = {sum}");

    // ──────────────────────────────────────────────
    // 3. USING IMPORTED ITEMS
    // ──────────────────────────────────────────────
    println!("\n─── Imported Functions ───");
    let diff = subtract(10, 3);
    println!("  subtract(10, 3) = {diff}");

    // ──────────────────────────────────────────────
    // 4. USING AN INLINE MODULE
    // ──────────────────────────────────────────────
    println!("\n─── Inline Module (utils) ───");
    utils::print_result("The answer", 42);
    utils::print_result("Pi", 3.14159);

    // ──────────────────────────────────────────────
    // 5. USING SUB-MODULES VIA `as` KEYWORD
    // ──────────────────────────────────────────────
    println!("\n─── `as` Keyword Import ───");
    match ops::divide(15, 4) {
        Ok(result) => utils::print_result("15 / 4", result),
        Err(e) => println!("  Error: {e}"),
    }

    match ops::modulo(17, 5) {
        Ok(result) => utils::print_result("17 % 5", result),
        Err(e) => println!("  Error: {e}"),
    }

    // ──────────────────────────────────────────────
    // 6. ERROR FROM SUB-MODULE
    // ──────────────────────────────────────────────
    println!("\n─── Error Handling Across Modules ───");
    match ops::divide(10, 0) {
        Ok(result) => utils::print_result("10 / 0", result),
        Err(e) => println!("  Error from ops::divide: {e}"),
    }

    // ──────────────────────────────────────────────
    // 7. pub(crate) VISIBILITY
    // ──────────────────────────────────────────────
    println!("\n─── pub(crate) Visibility ───");
    // `greetings::goodbye` is pub(crate) — accessible within the
    // library crate. From the binary crate, we call a wrapper
    // function in lib.rs that internally uses pub(crate) items.
    let farewell = beginner_modules::demo_goodbye("Charlie");
    println!("  {farewell}");

    // `greetings::internal_greeting` is PRIVATE:
    // The following would NOT compile:
    // let _ = greetings::internal_greeting();
    // Uncomment above to see: error[E0624] method `internal_greeting` is private

    // `helper::multiply` is pub(super) — only accessible within
    // the math module, not from main or lib.rs.
    // let _ = math::helper::multiply(2, 3); // ERROR: pub(super)

    // ──────────────────────────────────────────────
    // 8. NESTED IMPORT PATHS
    // ──────────────────────────────────────────────
    println!("\n─── Nested Imports ───");
    // Already imported above: use math::{add, subtract};
    let sum2 = add(100, 200);
    let diff2 = subtract(100, 50);
    println!("  add(100, 200) = {sum2}");
    println!("  subtract(100, 50) = {diff2}");

    // ──────────────────────────────────────────────
    // 9. MODULE TREE SUMMARY
    // ──────────────────────────────────────────────
    println!("\n─── Module Tree ───");
    println!("  src/lib.rs (crate root)");
    println!("  ├── greetings (src/greetings.rs)");
    println!("  │   ├── hello()              [pub]");
    println!("  │   ├── goodbye()            [pub(crate)]");
    println!("  │   └── internal_greeting()  [private]");
    println!("  ├── math (src/math/mod.rs)");
    println!("  │   ├── add()                [pub]");
    println!("  │   ├── subtract()           [pub]");
    println!("  │   ├── helper               [pub(super)]");
    println!("  │   └── operations (src/math/operations.rs)");
    println!("  │       ├── divide()         [pub]");
    println!("  │       └── modulo()         [pub]");
    println!("  └── utils (inline in lib.rs)");
    println!("      ├── print_result()       [pub]");
    println!("      └── internal_utils()     [private]");

    // ──────────────────────────────────────────────
    // SUMMARY
    // ──────────────────────────────────────────────
    println!("\n═══ Summary ═══");
    println!("✓ `mod` declares a module (in a file or inline)");
    println!("✓ `pub` makes items visible outside the module");
    println!("✓ `pub(crate)` restricts visibility to the crate");
    println!("✓ Private by default: only accessible within the module");
    println!("✓ `use` brings items into scope");
    println!("✓ `as` renames imports");
    println!("✓ Nested paths: `use module::{{item1, item2}}`");
    println!("✓ Re-exports: `pub use module::Item`");
}
