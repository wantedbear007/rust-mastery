// ============================================================================
// INTERMEDIATE: Lifetimes Deep Dive
// ============================================================================
//
// Lifetimes are Rust's mechanism for ensuring that references are always
// valid. They are a compile-time concept — zero runtime cost.
//
// Key concepts:
//   - Every reference has a lifetime: `&'a T`
//   - Lifetimes ensure references never outlive the data they point to
//   - The compiler infers lifetimes via the elision rules
//   - NLL (Non-Lexical Lifetimes) made borrows more ergonomic
//   - 'static is the longest possible lifetime (the entire program)
// ============================================================================

use std::fmt::Display;

// ============================================================================
// 1. BASIC LIFETIME ANNOTATIONS ON FUNCTIONS
// ============================================================================
//
// Without lifetimes:
//   fn longest(x: &str, y: &str) -> &str { }   // ERROR: missing lifetime
//
// With lifetimes, we tell the compiler that the returned reference lives
// as long as the shorter of x and y.

/// Returns the longer of two string slices.
/// The returned reference is valid for as long as BOTH inputs are valid.
pub fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

pub fn basic_function_demo() {
    println!("=== 1. Basic Lifetime Annotations ===");

    let s1 = String::from("short");
    let result;
    {
        let s2 = String::from("loooooong");
        result = longest(&s1, &s2);
        // `result` borrows from both s1 and s2, so s2 must outlive result.
        println!("  longest: {} (chars: {} vs {})", result, s1.len(), s2.len());
    }
    // println!("{}", result);  // ERROR: `s2` was dropped, `result` would dangle

    // Both inputs and output share THE SAME lifetime 'a, which is the
    // intersection (shorter) of the two input lifetimes.
    println!("  (result scope restricted to inner block — prevents dangling)");
}

// ============================================================================
// 2. THE THREE ELISION RULES
// ============================================================================
//
// Lifetime elision means the compiler can infer lifetimes in certain
// patterns, so you don't have to write them. The three rules are applied
// sequentially:
//
// RULE 1: Each input parameter that is a reference gets its OWN lifetime.
//         fn foo(x: &T, y: &U) → fn foo<'a, 'b>(x: &'a T, y: &'b U)
//
// RULE 2: If there is exactly ONE input lifetime, it's assigned to ALL
//         output lifetimes.
//         fn foo(x: &T) -> &U → fn foo<'a>(x: &'a T) -> &'a U
//
// RULE 3: If the receiver is &self or &mut self, its lifetime is assigned
//         to all output lifetimes (used in methods).

pub fn elision_rules_demo() {
    println!("\n=== 2. Three Elision Rules ===");

    // RULE 1 example: each parameter gets its own lifetime.
    fn _two_params<'a, 'b>(x: &'a str, y: &'b str) {
        // Without elision, we'd write the lifetimes explicitly.
        println!("  Rule 1: '{}' has lifetime 'a, '{}' has lifetime 'b", x, y);
    }

    // RULE 2 example: one input lifetime → output gets same lifetime.
    fn _first_word(s: &str) -> &str {
        // Elided: fn first_word<'a>(s: &'a str) -> &'a str
        s.split_whitespace().next().unwrap_or("")
    }

    // RULE 3 example: &self → output gets &self's lifetime.
    struct Excerpt<'a> {
        part: &'a str,
    }
    impl<'a> Excerpt<'a> {
        // Elided: fn get_part(&'a self) -> &'a str
        fn get_part(&self) -> &str {
            self.part
        }

        // Elided: fn announce_and_return<'a>(&'a self, announcement: &'b str) -> &'a str
        fn announce_and_return(&self, announcement: &str) -> &str {
            println!("  Attention: {}", announcement);
            self.part
        }
    }

    let excerpt = Excerpt {
        part: "elision rules are applied in order",
    };
    println!("  Rule 3: get_part returns &str with &self's lifetime");
    println!("    --> '{}'", excerpt.get_part());

    // Counterexample: no elision possible with multiple inputs and output.
    // fn pick_one(x: &str, y: &str) -> &str  // ERROR: two inputs, one output
    // → must write explicit lifetimes.
    fn _pick_one<'a>(x: &'a str, y: &'a str) -> &'a str {
        if x.len() > y.len() { x } else { y }
    }
    println!("  (Multiple inputs + output requires explicit lifetimes)");
}

// ============================================================================
// 3. MULTIPLE LIFETIME PARAMETERS
// ============================================================================

/// Returns the first argument. The two lifetimes are independent.
pub fn first_of_two<'a, 'b>(x: &'a str, _y: &'b str) -> &'a str {
    // The return value is tied only to 'a (the first parameter).
    x
}

/// Returns whichever string is longer. Both inputs must share the same
/// lifetime 'a because the return could be either.
pub fn longer_of_two<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

pub fn multiple_lifetimes_demo() {
    println!("\n=== 3. Multiple Lifetime Parameters ===");

    let s1 = String::from("alpha");
    {
        let s2 = String::from("beta");
        // first_of_two: return tied only to s1's lifetime.
        let result = first_of_two(&s1, &s2);
        println!("  first_of_two: {}", result);
        // result is valid as long as s1 is.
    }
    // `result` would still be valid here because it only borrows s1.
    // But we can't access it because it was in the inner scope.
    println!("  (first_of_two returned reference tied to first arg only)");
}

// ============================================================================
// 4. LIFETIME BOUNDS ON STRUCTS
// ============================================================================

/// A struct that holds a reference — the struct CANNOT outlive the
/// borrowed data.
pub struct Article<'a> {
    pub title: &'a str,
    pub body: &'a str,
}

impl<'a> Article<'a> {
    pub fn new(title: &'a str, body: &'a str) -> Self {
        Article { title, body }
    }

    pub fn summary(&self) -> &str {
        // Elided: fn summary(&'a self) -> &'a str
        if self.body.len() > 50 {
            &self.body[..47]
        } else {
            self.body
        }
    }
}

pub fn struct_lifetime_demo() {
    println!("\n=== 4. Lifetime Bounds on Structs ===");

    let title = String::from("Rust Lifetimes");
    let body = String::from("Lifetimes are a compile-time feature that \
                             ensures all borrows are valid. They have no \
                             runtime cost.");

    let article = Article::new(&title, &body);
    println!("  Title: {}", article.title);
    println!("  Summary: {}...", article.summary());
}

// ============================================================================
// 5. LIFETIME BOUNDS ON IMPL BLOCKS
// ============================================================================

impl<'a> Display for Article<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Article({}: {} bytes)", self.title, self.body.len())
    }
}

/// A wrapper that requires `T: 'a` — T must live at least as long as 'a.
pub struct Wrapper<'a, T: 'a> {
    pub reference: &'a T,
}

impl<'a, T: 'a> Wrapper<'a, T> {
    pub fn new(reference: &'a T) -> Self {
        Wrapper { reference }
    }

    pub fn get(&self) -> &'a T {
        self.reference
    }
}

pub fn impl_lifetime_demo() {
    println!("\n=== 5. Lifetime Bounds on impl Blocks ===");

    let value = 42;
    let wrapped = Wrapper::new(&value);
    println!("  Wrapper contains: {}", wrapped.get());
}

// ============================================================================
// 6. THE 'static LIFETIME
// ============================================================================
//
// 'static means the reference is valid for the ENTIRE program duration.
// This is the longest possible lifetime.

/// String literals (&'static str) are baked into the binary.
pub const GREETING: &str = "Hello, world!"; // actually &'static str

pub fn static_lifetime_demo() {
    println!("\n=== 6. 'static Lifetime ===");

    // String literals have type &'static str.
    let s: &'static str = "I live forever (in the binary)";
    println!("  Static str: {}", s);

    // const and static items have 'static lifetime by definition.
    println!("  Const GREETING: {}", GREETING);

    // Box::leak can create 'static references from heap allocations.
    let boxed = Box::new(42);
    let leaked: &'static i32 = Box::leak(boxed);
    println!("  Box::leak gives 'static ref: {}", leaked);

    // Using 'static as a trait bound: T must not contain any non-'static
    // references. This is common in thread spawning.
    fn spawn_static<T: 'static + Send>(val: T) -> std::thread::JoinHandle<T> {
        std::thread::spawn(move || val)
    }

    let handle = spawn_static(100);
    println!("  Thread returned: {}", handle.join().unwrap());

    // WARNING: Not everything 'static lasts forever! 'static as a bound
    // on a type parameter means "no borrowed data" (owned or 'static refs).
    // Only &'static T literals actually live for the program's duration.
    println!("  'static bound means: no borrowed data (or 'static only)");
}

// ============================================================================
// 7. LIFETIME COERCION
// ============================================================================
//
// Longer lifetimes can be coerced into shorter ones. This is safe: if a
// reference lives longer, it's fine to treat it as if it lived shorter.

pub fn lifetime_coercion_demo() {
    println!("\n=== 7. Lifetime Coercion (Subtyping) ===");

    let long_lived = String::from("I live long");
    let long_ref: &'static str = "static data";

    // A 'static reference can be coerced to any shorter lifetime.
    fn takes_any<'a>(s: &'a str) -> &'a str {
        s
    }

    // Coercion happens here: &'static str → &'a str for any 'a.
    let result = takes_any(long_ref);
    println!("  Coerced 'static -> 'a: {}", result);

    // Also works the other way: &'long str can be used where &'short str
    // is expected, as long as 'long outlives 'short.
    let short_lived = String::from("I live short");
    // &long_lived has a longer lifetime than &short_lived (in this scope),
    // but both can be passed to the same function.
    println!("  Coerced long -> short: {}", takes_any(&long_lived));
    println!("  Also fine: {}", takes_any(&short_lived));
}

// ============================================================================
// 8. NLL — NON-LEXICAL LIFETIMES
// ============================================================================
//
// Before NLL (stabilized in Rust 2018 edition), borrows lasted until the
// end of the scope. With NLL, borrows last only until they are last used.

pub fn nll_demo() {
    println!("\n=== 8. NLL (Non-Lexical Lifetimes) ===");

    let mut data = vec![1, 2, 3, 4, 5];

    // Mutable borrow used in the closure.
    let first = &data[0]; // shared borrow starts here

    // With NLL: shared borrow of `data` ends here (last use of `first`)
    println!("  First element: {}", first);
    // --- shared borrow ENDS here (NLL) ---

    // Without NLL (pre-2018), this would be an error because the shared
    // borrow lasted until the end of the scope.
    data.push(6); // mutable borrow — OK with NLL

    println!("  After push: {:?}", data);

    // Another NLL example: separate mutable borrows.
    let mut vec = vec![1, 2, 3];
    let x = &mut vec[0]; // first mutable borrow
    *x += 1;
    // x is no longer used after this point — borrow ends here (NLL)

    let y = &mut vec[1]; // second mutable borrow — OK with NLL
    *y += 10;

    println!("  After NLL borrows: {:?}", vec);
}

// ============================================================================
// 9. COMMON ERRORS (Commented Out)
// ============================================================================

/// Demonstrates common lifetime errors with ASCII reference validity
/// diagrams.
pub fn common_errors_demo() {
    println!("\n=== 9. Common Lifetime Errors ===");

    // ERROR 1: Returning a reference to a local variable.
    //
    // fn dangling() -> &str {
    //     let s = String::from("hello");
    //     &s   // ERROR: `s` is dropped here; returning a dangling pointer
    // }
    //
    // Diagram:
    //   fn dangling() -> &'a str {
    //       let s: String = "...";   // ──┐
    //       &s                        //  │ 'a?
    //   }                             // ──┘ s dropped here — invalid!
    //   // The returned reference would point to freed memory.

    println!("  Error 1: Cannot return reference to local variable (dangling)");

    // ERROR 2: Lifetime mismatch.
    //
    // fn invalid<'a>(x: &'a str, y: &str) -> &'a str {
    //     y  // ERROR: `y` has a different lifetime than 'a
    // }
    //
    // Diagram:
    //   fn invalid<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    //       // 'b might be shorter than 'a — returning y would be unsound
    //       y  // y has lifetime 'b, not 'a
    //   }

    println!("  Error 2: Returned reference must match declared output lifetime");

    // ERROR 3: Borrowing after move.
    //
    // let s = String::from("hello");
    // let r = &s;
    // drop(s);  // ERROR: cannot move out of `s` because it's borrowed
    // println!("{}", r);

    println!("  Error 3: Cannot move a value while it's borrowed");

    // ERROR 4: Mutable borrow after immutable borrow (without NLL).
    //
    // let mut v = vec![1, 2, 3];
    // let r1 = &v;
    // let r2 = &mut v;  // ERROR: cannot borrow as mutable because also immutable
    // println!("{}", r1);

    println!("  Error 4: Cannot borrow as mutable while immutable borrow exists");

    println!("  (All errors are commented out with explanations above)");
}

// ============================================================================
// 10. ASCII DIAGRAMS SHOWING REFERENCE VALIDITY
// ============================================================================

pub fn diagrams_demo() {
    println!("\n=== 10. Reference Validity Diagrams ===");

    println!("  ┌─────────────────────────────────────────────────────┐");
    println!("  │  Example: longest function                          │");
    println!("  │                                                     │");
    println!("  │  fn longest<'a>(x: &'a str, y: &'a str) -> &'a str │");
    println!("  │                                                     │");
    println!("  │  let s1 = String::from(\"short\");                    │");
    println!("  │  ─── s1 lives ──────────────────────────────────▶   │");
    println!("  │                                                     │");
    println!("  │  let result;                                        │");
    println!("  │  ─── result lives ──────────────────────────────▶   │");
    println!("  │                                                     │");
    println!("  │  {{                                                   │");
    println!("  │    let s2 = String::from(\"longer\");                 │");
    println!("  │    ─── s2 lives ──────────────────┐                  │");
    println!("  │                                   │                  │");
    println!("  │    result = longest(&s1, &s2);    │ 'a (shorter)    │");
    println!("  │    │                              │                  │");
    println!("  │  }} ← s2 dropped here              ◄── 'a ends here  │");
    println!("  │                                                     │");
    println!("  │  // result can't be used — would dangle             │");
    println!("  └─────────────────────────────────────────────────────┘");

    println!();
    println!("  ┌─────────────────────────────────────────────────────┐");
    println!("  │  Example: struct with lifetime                      │");
    println!("  │                                                     │");
    println!("  │  struct Article<'a> {{                               │");
    println!("  │      title: &'a str,    ──┐                        │");
    println!("  │      body: &'a str,      ──┤ same lifetime 'a      │");
    println!("  │  }}                          │                        │");
    println!("  │                             │                        │");
    println!("  │  let title = String::new(); ──┘ (must outlive)      │");
    println!("  │  let article = Article {{ ... }};                     │");
    println!("  │  drop(title);  // ERROR! article still borrows it  │");
    println!("  └─────────────────────────────────────────────────────┘");
}

// ============================================================================
// MAIN
// ============================================================================

fn main() {
    println!("============================================================");
    println!("  INTERMEDIATE: Lifetimes Deep Dive");
    println!("============================================================");

    basic_function_demo();
    elision_rules_demo();
    multiple_lifetimes_demo();
    struct_lifetime_demo();
    impl_lifetime_demo();
    static_lifetime_demo();
    lifetime_coercion_demo();
    nll_demo();
    common_errors_demo();
    diagrams_demo();

    println!("\n============================================================");
    println!("  All lifetime demonstrations completed.");
    println!("============================================================");
}
