// ============================================================================
// INTEGRATION TEST for intermediate-testing
// ============================================================================
//
// Integration tests test the crate's PUBLIC API from an external
// perspective. They are compiled as separate binaries and can only use
// the public interface (pub fn, pub struct, etc.).
//
// Unlike unit tests (in src/lib.rs), integration tests CANNOT access
// private functions.
//
// These tests use std library only.
// ============================================================================

// The crate name as defined in Cargo.toml: intermediate-testing
// Rust converts hyphens to underscores for the crate name.
use intermediate_testing::*;

// -----------------------------------------------------------------------
// Integration tests for fibonacci
// -----------------------------------------------------------------------

#[test]
fn integration_test_fibonacci_sequence() {
    // Test the first 10 Fibonacci numbers.
    let expected = vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34];
    for (i, &exp) in expected.iter().enumerate() {
        assert_eq!(
            fibonacci(i as u32),
            exp,
            "fibonacci({}) should be {}",
            i,
            exp
        );
    }
}

#[test]
fn integration_test_fibonacci_large_values() {
    // Known values for larger indices.
    assert_eq!(fibonacci(50), 12_586_269_025);
    assert_eq!(fibonacci(60), 1_548_008_755_920);
}

// -----------------------------------------------------------------------
// Integration tests for is_prime
// -----------------------------------------------------------------------

#[test]
fn integration_test_primes_in_range() {
    // Test all primes up to 50.
    let primes_up_to_50: &[u64] = &[
        2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47,
    ];
    for n in 0..=50 {
        let expected = primes_up_to_50.contains(&n);
        assert_eq!(
            is_prime(n),
            expected,
            "is_prime({}) should be {}",
            n,
            expected
        );
    }
}

#[test]
fn integration_test_primes_special_cases() {
    // Edge cases.
    assert!(!is_prime(0), "0 is not prime");
    assert!(!is_prime(1), "1 is not prime");
    assert!(is_prime(2), "2 is prime");
    assert!(is_prime(3), "3 is prime");
}

// -----------------------------------------------------------------------
// Integration tests for factorial
// -----------------------------------------------------------------------

#[test]
fn integration_test_factorial_values() {
    assert_eq!(factorial(0), 1);
    assert_eq!(factorial(1), 1);
    assert_eq!(factorial(5), 120);
    assert_eq!(factorial(10), 3_628_800);
    assert_eq!(factorial(15), 1_307_674_368_000);
    assert_eq!(factorial(20), 2_432_902_008_176_640_000);
}

#[test]
fn integration_test_greet() {
    let greeting = greet("IntegrationTest");
    assert!(greeting.contains("IntegrationTest"));
    assert!(greeting.contains("Hello"));
    assert!(greeting.contains("Rust"));
}

// -----------------------------------------------------------------------
// Integration tests for find_max
// -----------------------------------------------------------------------

#[test]
fn integration_test_find_max_integers() {
    assert_eq!(find_max(&[10, 20, 30, 5, 15]), Some(30));
    assert_eq!(find_max(&[-5, -2, -10]), Some(-2));
    assert_eq!(find_max::<i32>(&[]), None);
    assert_eq!(find_max(&[42]), Some(42));
}

// -----------------------------------------------------------------------
// Integration tests for reverse_slice
// -----------------------------------------------------------------------

#[test]
fn integration_test_reverse_slice_even_length() {
    let mut arr = [1, 2, 3, 4];
    reverse_slice(&mut arr);
    assert_eq!(arr, [4, 3, 2, 1]);
}

#[test]
fn integration_test_reverse_slice_odd_length() {
    let mut arr = [1, 2, 3, 4, 5];
    reverse_slice(&mut arr);
    assert_eq!(arr, [5, 4, 3, 2, 1]);
}

#[test]
fn integration_test_reverse_slice_single_element() {
    let mut arr = [42];
    reverse_slice(&mut arr);
    assert_eq!(arr, [42]);
}

#[test]
fn integration_test_reverse_slice_empty() {
    let mut arr: [i32; 0] = [];
    reverse_slice(&mut arr);
    assert_eq!(arr, []);
}

// -----------------------------------------------------------------------
// Integration tests for divide
// -----------------------------------------------------------------------

#[test]
fn integration_test_divide_normal_cases() {
    assert_eq!(divide(10, 2), 5);
    assert_eq!(divide(100, 3), 33);
    assert_eq!(divide(-10, 2), -5);
    assert_eq!(divide(0, 5), 0);
}

// -----------------------------------------------------------------------
// Combined / sanity-check tests
// -----------------------------------------------------------------------

#[test]
fn integration_test_math_consistency() {
    // fibonacci numbers have the property: fib(n+1) / fib(n) ≈ φ (golden ratio)
    // Just a rough check for fib(20) / fib(19).
    let ratio = fibonacci(20) as f64 / fibonacci(19) as f64;
    let golden_ratio = (1.0 + 5.0_f64.sqrt()) / 2.0;
    let diff = (ratio - golden_ratio).abs();
    assert!(
        diff < 0.001,
        "Ratio {} too far from golden ratio {} (diff = {})",
        ratio,
        golden_ratio,
        diff
    );
}
