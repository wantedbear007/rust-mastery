//! # Rust Module System
//!
//! This crate demonstrates Rust's module hierarchy.
//!
//! ## Module Tree
//!
//! ```text
//! src/lib.rs (crate root)
//! ├── greetings (src/greetings.rs)
//! │   ├── hello()             [pub]
//! │   ├── goodbye()           [pub(crate)]
//! │   └── internal_greeting() [private]
//! ├── math (src/math/mod.rs)
//! │   ├── add()               [pub]
//! │   ├── subtract()          [pub]
//! │   ├── helper::multiply()  [pub(super)]
//! │   └── operations (src/math/operations.rs)
//! │       ├── divide()        [pub]
//! │       └── modulo()        [pub]
//! └── utils (inline module)
//!     ├── print_result()      [pub]
//!     └── internal_utils()    [private]
//! ```

pub mod greetings;
pub mod math;

/// Inline module (defined in this file).
pub mod utils {
    /// Prints a formatted result to stdout.
    pub fn print_result(label: &str, value: impl std::fmt::Display) {
        println!("  {label}: {value}");
    }

    /// Internal utility (not visible outside this module).
    fn internal_utils() {
        // This function is private to the `utils` module.
    }
}

/// Wrapper that calls pub(crate) function internally.
/// This demonstrates that pub(crate) items are accessible
/// within the same crate (the library), but not from external crates.
pub fn demo_goodbye(name: &str) -> String {
    greetings::goodbye(name)
}

/// Re-export commonly used items for convenience.
pub use greetings::hello;
pub use math::add;
