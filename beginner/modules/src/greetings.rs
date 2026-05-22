//! # Greetings Module
//!
//! Provides greeting-related functions.
//! Demonstrates `pub`, `pub(crate)`, and private visibility.

/// Public function: accessible from anywhere.
/// Greets a person by name.
pub fn hello(name: &str) -> String {
    format!("Hello, {name}! Welcome to Rust modules.")
}

/// Public to the crate only: accessible within `beginner-modules` only.
/// Not visible to external crates.
pub(crate) fn goodbye(name: &str) -> String {
    format!("Goodbye, {name}! See you next time.")
}

/// Private function: only accessible within this module.
fn internal_greeting() -> &'static str {
    "This is an internal greeting (not exported)."
}

/// Public function that uses an internal function internally.
pub fn demo_hello_internal() -> String {
    let _internal = internal_greeting();
    format!("Greetings module is working")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hello() {
        assert_eq!(hello("Alice"), "Hello, Alice! Welcome to Rust modules.");
    }

    #[test]
    fn test_goodbye() {
        assert_eq!(goodbye("Bob"), "Goodbye, Bob! See you next time.");
    }
}
