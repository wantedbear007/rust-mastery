//! # Math Module
//!
//! Provides basic arithmetic operations.
//! Contains a sub-module `operations`.

pub mod operations;

/// Adds two numbers.
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Subtracts two numbers.
pub fn subtract(a: i32, b: i32) -> i32 {
    a - b
}

/// Helper module with `pub(super)` visibility.
pub(super) mod helper {
    /// Visible to the parent module (math) only.
    pub(super) fn multiply(a: i32, b: i32) -> i32 {
        a * b
    }

    /// Private to the helper sub-module.
    fn helper_internal() {
        // Not visible outside this module.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn test_subtract() {
        assert_eq!(subtract(5, 3), 2);
    }

    #[test]
    fn test_multiply() {
        assert_eq!(helper::multiply(4, 3), 12);
    }
}
