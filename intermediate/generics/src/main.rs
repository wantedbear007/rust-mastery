// ============================================================================
// Rust Generics — Complete Demonstration
// ============================================================================
//
// Generics allow writing code that works with multiple types while
// maintaining type safety. All generics are resolved at compile time
// with zero runtime cost (monomorphization).

// ============================================================================
// SECTION 1: Generic Functions
// ============================================================================

/// Identity function — works for ANY type T.
fn identity<T>(x: T) -> T {
    x
}

/// Find the largest element in a slice (requires PartialOrd for comparison).
fn largest<T: PartialOrd + Copy>(list: &[T]) -> Option<T> {
    if list.is_empty() {
        return None;
    }
    let mut largest = list[0];
    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }
    Some(largest)
}

// ============================================================================
// SECTION 2: Generic Structs
// ============================================================================

/// A generic Point that works with any coordinate type.
struct Point<T> {
    x: T,
    y: T,
}

/// A pair that can hold two DIFFERENT types.
struct Pair<A, B> {
    first: A,
    second: B,
}

// ============================================================================
// SECTION 3: Generic Enums
// ============================================================================

/// Option-like enum — already in std, but re-implemented here.
enum MyOption<T> {
    MySome(T),
    MyNone,
}

/// Result-like enum.
enum MyResult<T, E> {
    MyOk(T),
    MyErr(E),
}

// ============================================================================
// SECTION 4: Generic Methods
// ============================================================================

impl<T> Point<T> {
    /// Returns a reference to x.
    fn x(&self) -> &T {
        &self.x
    }
}

// Methods can ADD new generic parameters.
impl<T> Point<T> {
    /// Mix this Point<T> with another Point<U> → Point<U>.
    fn mix_up<U>(self, other: Point<U>) -> Point<U> {
        Point {
            x: other.x,
            y: other.y,
        }
    }
}

// Methods can have trait bounds.
impl<T: Copy + std::fmt::Display> Point<T> {
    fn print_coords(&self) {
        println!("    Point({}, {})", self.x, self.y);
    }
}

// ============================================================================
// SECTION 5: Const Generics
// ============================================================================
//
// Const generics allow types to be parameterized by constant VALUES,
// not just types. Stabilized in Rust 1.51, enhanced in later versions.

/// A fixed-size array wrapper using const generics.
struct FixedArray<T, const N: usize> {
    items: [T; N],
}

impl<T: std::fmt::Debug, const N: usize> FixedArray<T, N> {
    fn display(&self) {
        println!("    FixedArray<{}, {}>: {:?}", std::any::type_name::<T>(), N, self.items);
    }
}

/// Const generics with expressions (Rust 1.59+).
// Note: In stable Rust, const generic expressions are limited.
// `{ 2 * N }` as a return type requires generic_const_exprs (nightly).
// We demonstrate the concept with N itself instead.
fn double_array<const N: usize>(arr: [i32; N]) -> [i32; N] {
    // We create a new array by mapping each element to double.
    // Each element is processed individually using a loop.
    let mut result = [0i32; N];
    let mut i = 0;
    while i < N {
        result[i] = arr[i] * 2;
        i += 1;
    }
    result
}

// ============================================================================
// SECTION 6: Generic Defaults
// ============================================================================
//
// Type parameters can have defaults (like in std::collections::HashMap).

struct HashMap<K, V, S = std::collections::hash_map::RandomState>(
    std::marker::PhantomData<(K, V, S)>,
);

impl<K, V> HashMap<K, V> {
    fn new() -> Self {
        HashMap(std::marker::PhantomData)
    }
}

// ============================================================================
// SECTION 7: Turbofish Syntax
// ============================================================================
//
// When Rust can't infer generic types, use turbofish: `::<>`

fn turbofish_examples() {
    // Explicit type annotation with turbofish
    let x: i32 = identity::<i32>(42);
    println!("  identity::<i32>(42) = {}", x);

    // Parse with turbofish
    let n: u64 = "42".parse::<u64>().unwrap();
    println!("  parse::<u64>(\"42\") = {}", n);

    // Collect with turbofish
    let nums: Vec<i32> = (0..5).collect::<Vec<i32>>();
    println!("  collect::<Vec<i32>>() = {:?}", nums);
}

// ============================================================================
// SECTION 8: Multiple Generic Parameters
// ============================================================================

fn swap<A, B>(pair: Pair<A, B>) -> Pair<B, A> {
    Pair {
        first: pair.second,
        second: pair.first,
    }
}

// ============================================================================
// SECTION 9: Type Parameters vs Associated Types
// ============================================================================
//
// TYPE PARAMETER:
//   - Multiple impls per type possible (e.g., From<T>)
//   - Caller chooses the type
//   - Use when: the type is an input or can vary
//
// ASSOCIATED TYPE:
//   - One impl per type (e.g., Iterator::Item)
//   - Implementor chooses the type
//   - Use when: the type is an output determined by the type

trait GenericIterator<T> {
    fn next(&mut self) -> Option<T>;
}

trait AssocIterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

// With generic trait, we can implement for multiple T:
struct Counter;

impl GenericIterator<u8> for Counter {
    fn next(&mut self) -> Option<u8> {
        Some(1)
    }
}

impl GenericIterator<String> for Counter {
    fn next(&mut self) -> Option<String> {
        Some("one".into())
    }
}

// ============================================================================
// SECTION 10: Monomorphization — What It Is
// ============================================================================
//
// MONOMORPHIZATION is Rust's strategy for compiling generics:
//
//   Generic source code  →  Compiler sees each concrete usage  →  Generates
//   specialized code for each concrete type.
//
// Example: `fn identity<T>(x: T) -> T`
//   - identity::<i32>(42) → compiler generates fn identity_i32(x: i32) -> i32
//   - identity::<f64>(3.14) → compiler generates fn identity_f64(x: f64) -> f64
//
// TRADEOFFS:
//   PROS:
//     ✓ Zero-cost abstraction — no runtime overhead vs hand-written code
//     ✓ Full inlining possible — better optimization
//     ✓ Static dispatch — no vtable lookup
//
//   CONS:
//     ✗ Larger binary — duplicated code per type
//     ✗ Longer compile times — more code to generate
//     ✗ Code bloat — especially with many generic parameters
//
// RUST VS C++ templates:
//   - Rust monomorphization is similar to C++ templates
//   - But Rust checks generic code ONCE (before monomorphization)
//   - C++ checks per instantiation (leading to SFINAE, etc.)

// ============================================================================
// SECTION 11: Performance Implications
// ============================================================================
//
// Generics are a TRUE ZERO-COST ABSTRACTION:
//   - No boxing required (like Java's type erasure)
//   - No vtable lookup (trait objects have one, but generics don't)
//   - No runtime type identification
//   - Code is as fast as if you wrote each version by hand
//
// The Rust compiler:
//   1. Type-checks the generic code once
//   2. Monomorphizes for each concrete usage
//   3. Optimizes each monomorphized copy independently

// ============================================================================
// MAIN
// ============================================================================

fn main() {
    println!();
    println!("===================================================================");
    println!("RUST GENERICS — COMPREHENSIVE DEMONSTRATION");
    println!("===================================================================");
    println!();

    // ------------------------------------------------------------------
    // Generic functions
    // ------------------------------------------------------------------
    println!("--- Generic Functions ---");
    println!("  identity(42) = {}", identity(42));
    println!("  identity(3.14) = {}", identity(3.14));
    println!("  identity(\"hello\") = {}", identity("hello"));
    println!();

    let numbers = vec![3, 7, 1, 9, 4];
    println!("  largest in {:?} = {:?}", numbers, largest(&numbers));

    // ------------------------------------------------------------------
    // Generic structs
    // ------------------------------------------------------------------
    println!();
    println!("--- Generic Structs ---");
    let int_point = Point { x: 5, y: 10 };
    let float_point = Point { x: 1.5, y: 3.2 };
    let pair = Pair {
        first: "hello",
        second: 42,
    };
    println!("  int_point.x = {}", int_point.x());
    println!("  pair: ({}, {})", pair.first, pair.second);

    // ------------------------------------------------------------------
    // Generic methods with bounds
    // ------------------------------------------------------------------
    println!();
    println!("--- Generic Methods ---");
    int_point.print_coords();

    let mixed = int_point.mix_up(float_point);
    println!("  mixed.x = {}, mixed.y = {}", mixed.x, mixed.y);

    // ------------------------------------------------------------------
    // Const generics
    // ------------------------------------------------------------------
    println!();
    println!("--- Const Generics ---");
    let arr = FixedArray::<i32, 3> { items: [10, 20, 30] };
    arr.display();

    let doubled = double_array([1, 2, 3]);
    println!("  double_array([1,2,3]) = {:?}", doubled);

    // Const generic works with any N:
    let doubled2 = double_array([1, 2, 3, 4, 5]);
    println!("  double_array([1,2,3,4,5]) = {:?}", doubled2);

    // ------------------------------------------------------------------
    // Turbofish
    // ------------------------------------------------------------------
    println!();
    println!("--- Turbofish Syntax ---");
    turbofish_examples();

    // ------------------------------------------------------------------
    // Multiple parameters
    // ------------------------------------------------------------------
    println!();
    println!("--- Multiple Generic Parameters ---");
    let p = Pair {
        first: 1,
        second: "two",
    };
    let swapped = swap(p);
    println!("  Swapped: ({}, {})", swapped.first, swapped.second);

    // ------------------------------------------------------------------
    // Type params vs associated types
    // ------------------------------------------------------------------
    println!();
    println!("--- Type Params vs Associated Types ---");
    let mut c = Counter;
    println!("  GenericIterator<u8>::next() = {:?}", <Counter as GenericIterator<u8>>::next(&mut c));
    println!("  GenericIterator<String>::next() = {:?}", <Counter as GenericIterator<String>>::next(&mut c));

    // ------------------------------------------------------------------
    // Summary
    // ------------------------------------------------------------------
    println!();
    println!("===================================================================");
    println!("GENERICS SUMMARY");
    println!("===================================================================");
    println!("  Generic functions : fn foo<T>(x: T) -> T");
    println!("  Generic structs   : struct Foo<T> {{ field: T }}");
    println!("  Generic enums     : enum Option<T> {{ Some(T), None }}");
    println!("  Generic methods   : impl<T> Foo<T> {{ fn bar(&self) }}");
    println!("  Const generics    : fn foo<const N: usize>()");
    println!("  Generic defaults  : struct Foo<T = DefaultType>");
    println!("  Turbofish         : foo::<Type>(args)");
    println!("  Multiple params   : struct Pair<A, B>");
    println!();
    println!("  Monomorphization: zero-cost abstraction at compile time.");
    println!("  No runtime overhead vs handwritten code.");
    println!("===================================================================");
    println!();
}
