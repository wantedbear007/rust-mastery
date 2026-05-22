// ============================================================================
// INTERMEDIATE: Testing — Library Module
// ============================================================================
//
// This library is used by:
//   - src/main.rs (binary demo)
//   - tests/integration_test.rs (integration tests)
//
// It provides public functions that unit tests and integration tests
// can verify.
// ============================================================================

// -----------------------------------------------------------------------
// Public API: Mathematical Utilities
// -----------------------------------------------------------------------

/// Returns the nth Fibonacci number (0-indexed).
///
/// # Examples
/// ```
/// use intermediate_testing::fibonacci;
/// assert_eq!(fibonacci(0), 0);
/// assert_eq!(fibonacci(1), 1);
/// assert_eq!(fibonacci(6), 8);
/// ```
pub fn fibonacci(n: u32) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => {
            let mut a = 0;
            let mut b = 1;
            for _ in 1..n {
                let next = a + b;
                a = b;
                b = next;
            }
            b
        }
    }
}

/// Checks if a number is prime.
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 || n == 3 {
        return true;
    }
    if n % 2 == 0 || n % 3 == 0 {
        return false;
    }
    let mut i = 5;
    while i * i <= n {
        if n % i == 0 || n % (i + 2) == 0 {
            return false;
        }
        i += 6;
    }
    true
}

/// Computes the factorial of n (n! = n * (n-1) * ... * 1).
///
/// # Panics
/// Panics if n > 20 (to avoid u64 overflow).
pub fn factorial(n: u64) -> u64 {
    assert!(n <= 20, "factorial: n must be <= 20 (u64 overflow)");
    (1..=n).product()
}

/// Divides `a` by `b`.
///
/// # Panics
/// Panics if b == 0.
pub fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("division by zero");
    }
    a / b
}

/// Greets a person by name.
pub fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome to Rust testing.", name)
}

// -----------------------------------------------------------------------
// Public API: Generic Utilities
// -----------------------------------------------------------------------

/// Finds the maximum element in a slice.
pub fn find_max<T: Ord + Copy>(slice: &[T]) -> Option<T> {
    slice.iter().copied().max()
}

/// Reverses a slice in place.
pub fn reverse_slice<T>(slice: &mut [T]) {
    let len = slice.len();
    for i in 0..len / 2 {
        slice.swap(i, len - 1 - i);
    }
}

// -----------------------------------------------------------------------
// Unit Tests
// -----------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    // -------------------------------------------------------------------
    // Basic tests
    // -------------------------------------------------------------------

    #[test]
    fn test_fibonacci_first_terms() {
        assert_eq!(fibonacci(0), 0);
        assert_eq!(fibonacci(1), 1);
        assert_eq!(fibonacci(2), 1);
        assert_eq!(fibonacci(3), 2);
        assert_eq!(fibonacci(4), 3);
        assert_eq!(fibonacci(5), 5);
        assert_eq!(fibonacci(6), 8);
        assert_eq!(fibonacci(7), 13);
    }

    #[test]
    fn test_fibonacci_large() {
        assert_eq!(fibonacci(20), 6765);
        assert_eq!(fibonacci(30), 832040);
    }

    #[test]
    fn test_is_prime_small() {
        assert!(!is_prime(0));
        assert!(!is_prime(1));
        assert!(is_prime(2));
        assert!(is_prime(3));
        assert!(!is_prime(4));
        assert!(is_prime(5));
        assert!(!is_prime(6));
        assert!(is_prime(7));
    }

    #[test]
    fn test_is_prime_large() {
        assert!(is_prime(7919)); // 1000th prime
        assert!(!is_prime(7920));
        assert!(is_prime(104729)); // 10000th prime
    }

    #[test]
    fn test_factorial() {
        assert_eq!(factorial(0), 1);
        assert_eq!(factorial(1), 1);
        assert_eq!(factorial(5), 120);
        assert_eq!(factorial(10), 3_628_800);
    }

    // -------------------------------------------------------------------
    // Test with assertions
    // -------------------------------------------------------------------

    #[test]
    fn test_greet_contains_name() {
        let result = greet("Alice");
        assert!(result.contains("Alice"), "Greeting should contain the name");
        assert!(result.contains("Rust"), "Greeting should mention Rust");
    }

    #[test]
    fn test_find_max() {
        assert_eq!(find_max(&[3, 1, 4, 1, 5]), Some(5));
        assert_eq!(find_max::<i32>(&[]), None);
        assert_eq!(find_max(&[42]), Some(42));
    }

    #[test]
    fn test_reverse_slice() {
        let mut arr = [1, 2, 3, 4, 5];
        reverse_slice(&mut arr);
        assert_eq!(arr, [5, 4, 3, 2, 1]);
    }

    // -------------------------------------------------------------------
    // #[should_panic] test
    // -------------------------------------------------------------------

    #[test]
    #[should_panic(expected = "division by zero")]
    fn test_divide_by_zero() {
        divide(10, 0);
    }

    #[test]
    #[should_panic(expected = "factorial: n must be <= 20")]
    fn test_factorial_overflow() {
        factorial(21);
    }

    // -------------------------------------------------------------------
    // #[ignore] test
    // -------------------------------------------------------------------

    #[test]
    #[ignore]
    fn test_slow_computation() {
        // This test is ignored by default. Run with:
        //   cargo test -- --ignored
        let result: u64 = (0..1_000_000).sum();
        assert_eq!(result, 499_999_500_000);
    }

    // -------------------------------------------------------------------
    // Test with Result<(), E>
    // -------------------------------------------------------------------

    #[test]
    fn test_result_return_type() -> Result<(), String> {
        if fibonacci(10) == 55 {
            Ok(())
        } else {
            Err(String::from("fibonacci(10) should be 55"))
        }
    }

    // -------------------------------------------------------------------
    // Test multiple conditions
    // -------------------------------------------------------------------

    #[test]
    fn test_divide_non_zero() {
        assert_eq!(divide(10, 2), 5);
        assert_eq!(divide(7, 3), 2);
        assert_eq!(divide(-10, 2), -5);
        assert_eq!(divide(0, 5), 0);
    }

    // -------------------------------------------------------------------
    // Test helper functions
    // -------------------------------------------------------------------

    #[test]
    fn test_find_max_with_structs() {
        #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
        struct Item(u32);
        let items = [Item(5), Item(3), Item(8), Item(1)];
        assert_eq!(find_max(&items), Some(Item(8)));
    }
}
