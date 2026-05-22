// ============================================================================
// INTERMEDIATE: Testing — Binary Module
// ============================================================================
//
// This binary demonstrates the library functions and provides a quick
// visual check. The actual testing is done in:
//   - src/lib.rs  → #[cfg(test)] mod tests (unit tests)
//   - tests/integration_test.rs (integration tests)
//
// Run tests with: cargo test -p intermediate-testing
// Run ignored tests: cargo test -p intermediate-testing -- --ignored
// ============================================================================

// Import the library crate.
use intermediate_testing::*;

fn main() {
    println!("============================================================");
    println!("  INTERMEDIATE: Testing (run `cargo test` to verify)");
    println!("============================================================");

    println!("\n--- Fibonacci ---");
    for i in 0..10 {
        println!("  fibonacci({}) = {}", i, fibonacci(i));
    }

    println!("\n--- Prime Check ---");
    for &n in &[1, 2, 3, 4, 5, 17, 18, 19, 20, 7919] {
        println!("  is_prime({}) = {}", n, is_prime(n));
    }

    println!("\n--- Factorial ---");
    for i in 0..=10 {
        println!("  {}! = {}", i, factorial(i));
    }

    println!("\n--- Greetings ---");
    println!("  greet(\"Alice\") = \"{}\"", greet("Alice"));
    println!("  greet(\"Bob\") = \"{}\"", greet("Bob"));

    println!("\n--- Find Max ---");
    println!("  find_max(&[3, 1, 4, 1, 5]) = {:?}", find_max(&[3, 1, 4, 1, 5]));
    println!("  find_max::<i32>(&[]) = {:?}", find_max::<i32>(&[]));

    println!("\n--- Reverse Slice ---");
    let mut arr = [1, 2, 3, 4, 5];
    println!("  Before: {:?}", arr);
    reverse_slice(&mut arr);
    println!("  After:  {:?}", arr);

    println!("\n--- Division ---");
    println!("  10 / 2 = {}", divide(10, 2));

    println!("\n============================================================");
    println!("  Run `cargo test -p intermediate-testing` for tests.");
    println!("  Run `cargo test -p intermediate-testing -- --ignored`");
    println!("  to run ignored tests.");
    println!("============================================================");
}
