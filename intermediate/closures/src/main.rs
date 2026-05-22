// ============================================================================
// INTERMEDIATE: Closures in Rust
// ============================================================================
//
// A closure is an anonymous function that can capture variables from its
// surrounding environment. Closures are essentially syntactic sugar for
// implementing one of the Fn/FnMut/FnOnce traits.
//
// Key concepts:
// - Closures can capture by reference (&T), mutable reference (&mut T), or
//   by value (T), depending on how the captured variable is used.
// - The compiler infers which Fn trait to implement based on body usage.
// - The `move` keyword forces by-value capture (ownership transfer).
// - Closures are zero-cost: they desugar to anonymous structs + trait impls.
// ============================================================================

use std::thread;

// --------------------------------------------------------------------------
// 1. BASIC CLOSURE SYNTAX
// --------------------------------------------------------------------------

/// Demonstrate all forms of closure syntax.
pub fn syntax_demo() {
    println!("=== 1. Closure Syntax ===");

    // Form 1: Full annotation (rarely needed)
    let add_full: fn(i32, i32) -> i32 = |a: i32, b: i32| -> i32 { a + b };
    println!("  Full annotation: add_full(3, 4) = {}", add_full(3, 4));

    // Form 2: Type inference on parameters
    let add_inferred = |a, b| a + b;
    println!("  Inferred types: add_inferred(10, 20) = {}", add_inferred(10, 20));

    // Form 3: Single expression (no braces needed)
    let square = |x: i32| x * x;
    println!("  Single expr: square(6) = {}", square(6));

    // Form 4: Multi-statement body with braces
    let complex = |x: i32| -> i32 {
        let y = x * 2;
        let z = y + 10;
        z / 3
    };
    println!("  Multi-stmt: complex(7) = {}", complex(7));

    // Form 5: No arguments
    let answer = || 42;
    println!("  No args: answer() = {}", answer());
}

// --------------------------------------------------------------------------
// 2. TYPE INFERENCE vs EXPLICIT TYPES
// --------------------------------------------------------------------------

pub fn inference_demo() {
    println!("\n=== 2. Type Inference vs Explicit Types ===");

    // The closure's parameter and return types are inferred from first use.
    let inferred = |x| x * 2; // type deduced when called
    // This would fail if never called — compiler can't infer.

    // You can help inference with a type ascription in the closure:
    let typed = |x: f64| -> f64 { x * 2.0 };

    // Once inferred, the closure becomes a fixed concrete type.
    // This means you CANNOT call it with different types later:
    // inferred(3.0)  // ERROR: expected integer, found float

    println!("  inferred(5)  = {}", inferred(5));
    println!("  typed(2.5)   = {}", typed(2.5));

    // Closures that don't capture can be coerced to `fn` pointers.
    let fn_ptr: fn(i32) -> i32 = |x| x + 1;
    println!("  fn pointer: fn_ptr(99) = {}", fn_ptr(99));
}

// --------------------------------------------------------------------------
// 3. THE THREE Fn TRAITS
// --------------------------------------------------------------------------

/// Demonstrates how closures implement Fn, FnMut, or FnOnce based on what
/// they do with captured variables.
pub fn fn_traits_demo() {
    println!("\n=== 3. Fn / FnMut / FnOnce Traits ===");

    // --- Fn: borrows immutably, can be called multiple times, even
    //     concurrently. This is the most restrictive capture mode.

    let data = vec![1, 2, 3];
    let fn_closure = || {
        // Borrows `data` immutably (&Vec<i32>).
        println!("    Fn closure: data has {} elements", data.len());
        // data.push(4); // NOT allowed — would need &mut access
    };
    // Fn closures can be called many times:
    fn_closure();
    fn_closure();
    // `data` is still usable here because the closure only borrowed it.
    println!("    data is still available: {:?}", data);

    // --- FnMut: borrows mutably, can be called many times but NOT
    //     concurrently. The closure itself must be `mut`.

    let mut counter = 0;
    {
        let mut fn_mut_closure = || {
            counter += 1; // borrows `counter` mutably
            println!("    FnMut: counter = {}", counter);
        };
        fn_mut_closure(); // counter -> 1
        fn_mut_closure(); // counter -> 2
        fn_mut_closure(); // counter -> 3
    } // `fn_mut_closure` goes out of scope, releasing the mutable borrow

    // `counter` is usable again.
    println!("    counter after FnMut calls: {}", counter);

    // --- FnOnce: consumes captured variables by value, can be called
    //     only ONCE.

    let name = String::from("Rust");
    let fn_once_closure = || {
        // drop(name);   // consumes `name` — makes this FnOnce
        println!("    FnOnce: Hello, {}!", name);
        drop(name); // name is moved into the closure and dropped
    };
    fn_once_closure();
    // fn_once_closure(); // ERROR: closure was already called (consumed)
    // println!("name: {}", name); // ERROR: name was moved
}

// --------------------------------------------------------------------------
// 4. THE move KEYWORD
// --------------------------------------------------------------------------

/// `move` forces closures to take ownership of captured variables.
/// This is essential when spawning threads or returning closures from
/// functions (where the original scope no longer exists).
pub fn move_demo() {
    println!("\n=== 4. The `move` Keyword ===");

    let message = String::from("Hello from spawned thread");

    // Without `move`, this would fail because the closure borrows `message`,
    // but the thread might outlive the current function.
    //
    // `move` forces the closure to take ownership of `message`, moving the
    // String into the closure. The original variable is no longer valid.
    let handle = thread::spawn(move || {
        println!("    Thread says: {}", message);
    });

    // println!("{}", message); // ERROR: `message` was moved into the closure

    handle.join().unwrap();

    // Another example: returning a closure from a function.
    // Without `move`, the closure would capture by reference, but the
    // captured variables would be dropped when the function returns.

    fn make_adder(x: i32) -> impl Fn(i32) -> i32 {
        // `move` is required because `x` must be owned by the closure.
        move |y| x + y
    }

    let add_five = make_adder(5);
    println!("    make_adder(5)(10) = {}", add_five(10));
    let add_ten = make_adder(10);
    println!("    make_adder(10)(20) = {}", add_ten(20));
}

// --------------------------------------------------------------------------
// 5. CLOSURES AS FUNCTION ARGUMENTS
// --------------------------------------------------------------------------

/// Closures can be passed as arguments using `impl Fn`, `impl FnMut`, or
/// `impl FnOnce` — or via generics with trait bounds.
pub fn closures_as_args_demo() {
    println!("\n=== 5. Closures as Function Arguments ===");

    // --- Using `impl Fn` (takes Fn, FnMut, or FnOnce) ---

    fn apply_twice<F>(f: F, x: i32) -> i32
    where
        F: Fn(i32) -> i32,
    {
        f(f(x))
    }

    let double = |x| x * 2;
    let result = apply_twice(double, 3); // (3*2)*2 = 12
    println!("    apply_twice(double, 3) = {}", result);

    // --- Using `impl FnMut` ---

    fn for_each<F>(items: &[i32], mut f: F)
    where
        F: FnMut(&i32),
    {
        for item in items {
            f(item);
        }
    }

    let mut sum = 0;
    for_each(&[1, 2, 3, 4, 5], |x| sum += x);
    println!("    for_each sum = {}", sum);

    // --- Using `impl FnOnce` ---

    fn with_value<F>(val: String, f: F)
    where
        F: FnOnce(String),
    {
        f(val); // consumes `val`
    }

    with_value("Hello".to_string(), |s| println!("    FnOnce got: {}", s));
}

// --------------------------------------------------------------------------
// 6. RETURNING CLOSURES
// --------------------------------------------------------------------------

/// Returning closures requires `impl Fn*` or `Box<dyn Fn*>`.
pub fn returning_closures_demo() {
    println!("\n=== 6. Returning Closures ===");

    // Returning a closure with `impl Fn` (concrete type, zero-cost).
    fn make_multiplier(factor: f64) -> impl Fn(f64) -> f64 {
        // `move` is required: `factor` must be owned by the closure.
        move |x| x * factor
    }

    let times_three = make_multiplier(3.0);
    println!("    make_multiplier(3)(4.0) = {}", times_three(4.0));

    // Returning different closures based on a condition requires
    // `Box<dyn Fn>` (dynamic dispatch) because the size isn't known
    // at compile time.
    fn choose_op(kind: &str) -> Box<dyn Fn(i32) -> i32> {
        if kind == "double" {
            Box::new(|x| x * 2)
        } else {
            Box::new(|x| x + 1)
        }
    }

    let op = choose_op("double");
    println!("    choose_op(\"double\")(5) = {}", op(5));
    let op = choose_op("increment");
    println!("    choose_op(\"increment\")(5) = {}", op(5));
}

// --------------------------------------------------------------------------
// 7. CAPTURING: BY REFERENCE vs BY VALUE
// --------------------------------------------------------------------------

pub fn capture_mode_demo() {
    println!("\n=== 7. Capturing: Reference vs Value ===");

    let mut s = String::from("hello");

    // Capture by mutable reference: the closure modifies `s`.
    let mut mut_ref_closure = || {
        s.push_str(" world");
        println!("    mut ref: {}", s);
    };
    mut_ref_closure();
    // `s` is usable again after the closure's borrow is released.
    println!("    s after mut ref capture: {}", s);

    // Capture by value: the closure takes ownership.
    let value_closure = || {
        let owned = s; // moves `s` into the closure
        println!("    by value: {}", owned);
        // `owned` is dropped at the end of the closure
    };
    value_closure();
    // println!("{}", s); // ERROR: `s` was moved
}

// --------------------------------------------------------------------------
// 8. CLOSURES WITH ITERATORS
// --------------------------------------------------------------------------

/// Closures are used extensively with iterator adapters.
pub fn iterator_closure_demo() {
    println!("\n=== 8. Closures with Iterators ===");

    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // Chained closures: filter, map, sum
    let sum_of_squares: i32 = numbers
        .iter()
        .filter(|&&x| x % 2 == 0)      // keep even numbers
        .map(|&x| x * x)               // square them
        .sum();                         // sum the squares

    println!("    Sum of squares of evens: {}", sum_of_squares);

    // Using closures for configuration (builder pattern):
    let threshold = 5;
    let filtered_sum: i32 = numbers
        .iter()
        .filter(|&&x| x > threshold)
        .sum();
    println!("    Sum of numbers > 5: {}", filtered_sum);

    // Closure capturing a local variable for use in iterator adapters:
    let offset = 100;
    let transformed: Vec<i32> = numbers
        .iter()
        .map(|x| x * 10 + offset)
        .collect();
    println!("    Transformed: {:?}", transformed);
}

// --------------------------------------------------------------------------
// 9. CLOSURES AS CALLBACKS
// --------------------------------------------------------------------------

/// Simulates a simple event-driven callback pattern.
pub fn callback_demo() {
    println!("\n=== 9. Closures as Callbacks ===");

    struct Button {
        label: String,
        on_click: Box<dyn Fn()>,
    }

    let _clicks = 0;
    let button = Button {
        label: "Click me".to_string(),
        on_click: Box::new(move || {
            // Note: `_clicks` would need to be Rc<RefCell> for shared state
            println!("    Button clicked!");
        }),
    };
    (button.on_click)();
    println!("    Button label: {}", button.label);
}

// --------------------------------------------------------------------------
// 10. PERFORMANCE: CLOSURES ARE ZERO-COST
// --------------------------------------------------------------------------

/// Closures desugar to anonymous structs with `impl Fn*`. There is no
/// heap allocation or dynamic dispatch unless you explicitly use
/// `Box<dyn Fn>`.
pub fn performance_demo() {
    println!("\n=== 10. Performance: Zero-Cost Closures ===");

    // This closure desugars to:
    //   struct MyClosure { x: i32 }
    //   impl FnOnce<(i32,)> for MyClosure { ... }
    // No boxing, no vtable — the call is inlined.

    let x = 10;
    let closure = |y| x + y; // zero-cost abstraction

    // The compiler will inline this to a simple add.
    let result = closure(5);
    println!("    closure(5) = {} (inlined, no overhead)", result);

    // To verify: compare against a hand-written function.
    fn add(x: i32, y: i32) -> i32 {
        x + y
    }
    let direct = add(10, 5);
    println!("    add(10, 5) = {} (identical performance)", direct);
}

// ============================================================================
// MAIN
// ============================================================================

fn main() {
    println!("============================================================");
    println!("  INTERMEDIATE: Closures Deep Dive");
    println!("============================================================");

    syntax_demo();
    inference_demo();
    fn_traits_demo();
    move_demo();
    closures_as_args_demo();
    returning_closures_demo();
    capture_mode_demo();
    iterator_closure_demo();
    callback_demo();
    performance_demo();

    println!("\n============================================================");
    println!("  All closure demonstrations completed.");
    println!("============================================================");
}
