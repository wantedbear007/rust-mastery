//! # Slices in Rust
//!
//! A slice is a **dynamically-sized view** into a contiguous sequence of
//! elements. Slices are **borrowed** and do **not** own the data.
//!
//! - `&str`: string slice (view into a UTF-8 string)
//! - `&[T]`: slice of any type T
//! - `&mut [T]`: mutable slice
//!
//! ## Memory Layout:
//!
//! ```text
//! String (owner):
//! +-----------+----------+----------+
//! |  ptr      |  len: 11 |  cap: 11 |
//! +----|------+----------+----------+
//!      v
//!    +-----------------------------+
//!    | h | e | l | l | o |   | w | o | r | l | d |
//!    +-----------------------------+
//!      ^
//!      |
//! &s[0..5]  (string slice):
//! +-----------+----------+
//! |  ptr      |  len: 5  |    <-- no capacity field!
//! +----|------+----------+
//!      |
//!      └── points to same heap memory
//! ```

fn main() {
    // ──────────────────────────────────────────────
    // 1. STRING SLICES (&str)
    // ──────────────────────────────────────────────
    println!("═══ String Slices (&str) ═══");

    let s = String::from("hello world");

    let hello: &str = &s[0..5];  // "hello"
    let world: &str = &s[6..11]; // "world"
    println!("hello: {hello}, world: {world}");

    // Slice from start (omit 0):
    let from_start = &s[..5];    // same as &s[0..5]
    println!("from start: {from_start}");

    // Slice to end (omit end):
    let to_end = &s[6..];        // same as &s[6..11]
    println!("to end: {to_end}");

    // Full slice:
    let full = &s[..];           // entire string
    println!("full: {full}");

    // ──────────────────────────────────────────────
    // 2. ARRAY SLICES (&[T])
    // ──────────────────────────────────────────────
    println!("\n═══ Array Slices (&[T]) ═══");

    let arr: [i32; 5] = [1, 2, 3, 4, 5];

    let slice1: &[i32] = &arr[1..4];   // [2, 3, 4]
    let slice2: &[i32] = &arr[..3];    // [1, 2, 3]
    let slice3: &[i32] = &arr[2..];    // [3, 4, 5]

    println!("arr: {arr:?}");
    println!("slice1 [1..4]: {slice1:?}");
    println!("slice2 [..3]: {slice2:?}");
    println!("slice3 [2..]: {slice3:?}");

    // ──────────────────────────────────────────────
    // 3. MUTABLE SLICES (&mut [T])
    // ──────────────────────────────────────────────
    println!("\n═══ Mutable Slices (&mut [T]) ═══");

    let mut numbers = [10, 20, 30, 40, 50];
    let mid: &mut [i32] = &mut numbers[1..4]; // [20, 30, 40]

    // Modify through the mutable slice:
    for n in mid.iter_mut() {
        *n *= 10;
    }
    println!("After mutation via slice: {numbers:?}");

    // ──────────────────────────────────────────────
    // 4. SLICE BOUNDS AND PANICS
    // ──────────────────────────────────────────────
    println!("\n═══ Slice Bounds ═══");

    let data = [1, 2, 3];
    let safe = data.get(0..2); // Returns Option<&[i32]>
    println!("safe get (in bounds): {safe:?}");

    let out_of_bounds = data.get(0..5); // Returns None, no panic
    println!("safe get (out of bounds): {out_of_bounds:?}");

    // Direct indexing panics on out of bounds:
    // let bad = &data[0..5]; // PANICS: index out of bounds
    // Uncomment above to see the panic.

    // ──────────────────────────────────────────────
    // 5. String vs &str
    // ──────────────────────────────────────────────
    println!("\n═══ String vs &str ═══");

    let string_type: String = String::from("I own my data");
    let str_type: &str = "I am a string literal (&str)";
    let borrowed: &str = &string_type; // Borrowing from String

    println!("String (owned, heap-allocated): {string_type}");
    println!("&str (borrowed, can be static): {str_type}");
    println!("&str (borrowed from String): {borrowed}");

    // ──────────────────────────────────────────────
    // 6. SLICING STRINGS (BYTE VS CHAR BOUNDARIES)
    // ──────────────────────────────────────────────
    println!("\n═══ UTF-8 String Slicing ═══");

    let greeting = String::from("Здравствуйте"); // Russian, 12 chars, 24 bytes

    // Slicing at a character boundary works:
    let first_word = &greeting[0..12]; // First 6 chars (12 bytes)
    println!("First 6 chars (12 bytes): {first_word}");

    // Slicing at a *non*-character boundary panics:
    // let bad = &greeting[0..1]; // PANICS: not on char boundary
    // Uncomment above to see the panic.

    // Safe way: use char_indices
    if let Some((byte_pos, _)) = greeting.char_indices().nth(4) {
        let safe_slice = &greeting[..byte_pos];
        println!("First 4 chars safely: {safe_slice}");
    }

    // ──────────────────────────────────────────────
    // 7. PASSING SLICES TO FUNCTIONS
    // ──────────────────────────────────────────────
    println!("\n═══ Slices in Functions ═══");

    let words = [1, 2, 3, 4, 5];
    print_slice(&words[1..4]);
    print_slice(&words); // Can pass full array reference too

    let text = String::from("functional programming");
    first_word_safe(&text);

    // ──────────────────────────────────────────────
    // 8. RELATIONSHIP WITH OWNERSHIP
    // ──────────────────────────────────────────────
    println!("\n═══ Slices and Ownership ═══");

    let owner = String::from("owner string");
    {
        let viewer: &str = &owner[..5]; // Borrowed view
        println!("viewer inside scope: {viewer}");
        // When viewer goes out of scope, owner is unaffected
    }
    println!("owner still valid: {owner}");

    // ──────────────────────────────────────────────
    // 9. SLICE METHODS
    // ──────────────────────────────────────────────
    println!("\n═══ Common Slice Methods ═══");

    let nums = [1, 2, 3, 4, 5];
    println!("Length: {}", nums.len());
    println!("Is empty: {}", nums.is_empty());
    println!("First: {:?}", nums.first());
    println!("Last: {:?}", nums.last());
    println!("First 3: {:?}", &nums[..3]);

    let empty_slice: &[i32] = &[];
    println!("Empty slice is empty: {}", empty_slice.is_empty());

    // Splitting:
    let split_at_3: (&[i32], &[i32]) = nums.split_at(3);
    println!("Split at 3: {split_at_3:?}");

    // ──────────────────────────────────────────────
    // 10. SUMMARY
    // ──────────────────────────────────────────────
    println!("\n═══ Summary ═══");
    println!("✓ &str: slice of a UTF-8 string (borrowed)");
    println!("✓ &[T]: slice of any contiguous sequence");
    println!("✓ &mut [T]: mutable slice (can modify elements)");
    println!("✓ Slices are fat pointers: [ptr, len] (no cap)");
    println!("✓ Slices don't own data; they borrow it");
    println!("✓ String slicing must respect UTF-8 char boundaries");
    println!("✓ Use .get() for bounds-safe access (returns Option)");
}

/// Prints any slice of i32 values.
fn print_slice(slice: &[i32]) {
    println!("Slice: {slice:?}, len: {}", slice.len());
}

/// Finds and prints the first word (up to first space) of a string.
fn first_word_safe(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            let word = &s[..i];
            println!("First word: '{word}'");
            return word;
        }
    }
    println!("First word: '{s}' (no space found)");
    s
}
