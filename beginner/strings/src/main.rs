//! # Strings in Rust
//!
//! Rust has two main string types:
//!
//! - **`String`**: owned, heap-allocated, growable UTF-8 string
//! - **`&str`**: borrowed string slice (view into UTF-8 data)
//!
//! ## Memory Layout:
//!
//! ```text
//! String "hello" layout on 64-bit:
//!
//! Stack (24 bytes)         Heap (5 bytes + padding)
//! ┌──────────────┐         ┌─────────────────────┐
//! │ ptr: 0x...   │─────►   │ h | e | l | l | o   │
//! │ len: 5       │         └─────────────────────┘
//! │ cap: 8       │
//! └──────────────┘
//! ```
//!
//! &str is a "fat pointer": `[ptr, len]` (no cap field).

fn main() {
    // ──────────────────────────────────────────────
    // 1. CREATING STRINGS
    // ──────────────────────────────────────────────
    println!("═══ Creating Strings ═══");

    // String::new() - empty string (no heap allocation)
    let mut empty = String::new();
    empty.push_str("filled");
    println!("String::new() with push: {empty}");

    // String::from() - from a string literal
    let s1 = String::from("hello");
    println!("String::from(): {s1}");

    // .to_string() method on &str
    let s2 = "world".to_string();
    println!(".to_string(): {s2}");

    // .to_owned() method on &str
    let s3 = "Rust".to_owned();
    println!(".to_owned(): {s3}");

    // From a char iterator:
    let chars: String = ['A', 'B', 'C'].iter().collect();
    println!("From iterator: {chars}");

    // ──────────────────────────────────────────────
    // 2. PUSHING (push, push_str)
    // ──────────────────────────────────────────────
    println!("\n═══ Pushing ═══");

    let mut s = String::from("foo");
    s.push_str("bar");       // Append a &str
    println!("After push_str: {s}");

    s.push('!');             // Append a single char
    println!("After push: {s}");

    // ──────────────────────────────────────────────
    // 3. CONCATENATION (+ operator, format!)
    // ──────────────────────────────────────────────
    println!("\n═══ Concatenation ═══");

    let a = String::from("Hello, ");
    let b = String::from("world!");

    // + operator: takes ownership of left operand, borrows right
    // Signature: fn add(self, s: &str) -> String
    let c = a + &b;  // a is MOVED into c
    println!("a + &b: {c}");
    // println!("{a}"); // ERROR: a was moved

    // format! macro: doesn't take ownership
    let d = String::from("Hello");
    let e = String::from("Rust");
    let f = format!("{d}, {e}!");
    println!("format!: {f}");
    println!("d still usable: {d}, e still usable: {e}");

    // Multiple concatenation:
    let words = format!("{} + {} = {}", "one", "two", "three");
    println!("format! multiple: {words}");

    // ──────────────────────────────────────────────
    // 4. INDEXING (DON'T!)
    // ──────────────────────────────────────────────
    println!("\n═══ Indexing (Why You Can't) ═══");

    let hindi = "नमस्ते".to_string(); // "namaste" in Hindi
    println!("Hindi greeting: {hindi}");
    println!("Length in bytes: {}", hindi.len());
    println!("Length in chars: {}", hindi.chars().count());

    // Strings don't support direct indexing:
    // let ch = hindi[0]; // COMPILE ERROR: String doesn't implement Index

    // Why? Because UTF-8 is a variable-width encoding.
    // 'न' is 2 bytes, 'म' is 2 bytes, 'स' is 2 bytes, '्त' is 2 bytes, 'े' is 2 bytes
    // So hindi[0] (1 byte) would cut a character in half.

    // ──────────────────────────────────────────────
    // 5. ITERATING (chars(), bytes())
    // ──────────────────────────────────────────────
    println!("\n═══ Iterating ═══");

    let text = "Rust 🦀".to_string();

    println!("Iterating chars:");
    for (i, c) in text.chars().enumerate() {
        println!("  char[{i}]: '{c}' (U+{:04X})", c as u32);
    }

    println!("Iterating bytes:");
    for (i, byte) in text.bytes().enumerate() {
        println!("  byte[{i}]: 0x{byte:02X}");
    }

    // ──────────────────────────────────────────────
    // 6. SLICING STRINGS PROPERLY
    // ──────────────────────────────────────────────
    println!("\n═══ Slicing Strings ═══");

    let phrase = String::from("Здравствуйте"); // Russian "hello"
    println!("Full phrase: {phrase}");

    // Slice at byte boundary (each Cyrillic char is 2 bytes):
    let first_two_chars = &phrase[0..4];
    println!("First two chars (bytes 0..4): {first_two_chars}");

    // Use .get() for safe slicing:
    let safe_slice = phrase.get(0..4);
    println!("Safe slice: {safe_slice:?}");

    let bad_slice = phrase.get(0..3); // Not on char boundary
    println!("Bad slice (bytes 0..3): {bad_slice:?}"); // None

    // ──────────────────────────────────────────────
    // 7. COMMON METHODS
    // ──────────────────────────────────────────────
    println!("\n═══ Common String Methods ═══");

    let original = String::from("  Hello, Rust World!  ");

    // trim
    println!("trim: '{}'", original.trim());

    // replace
    println!("replace: '{}'", original.replace("Rust", "C++"));

    // split
    let parts: Vec<&str> = original.trim().split(',').collect();
    println!("split: {parts:?}");

    // contains
    println!("contains 'Rust': {}", original.contains("Rust"));

    // starts_with / ends_with
    println!("starts_with '  ': {}", original.starts_with("  "));
    println!("ends_with '!  ': {}", original.ends_with("!  "));

    // to_lowercase / to_uppercase
    println!("lower: '{}'", original.trim().to_lowercase());
    println!("upper: '{}'", original.trim().to_uppercase());

    // len / is_empty / capacity
    let mut cap_demo = String::with_capacity(50);
    println!("Capacity: {}, Length: {}, Empty: {}", cap_demo.capacity(), cap_demo.len(), cap_demo.is_empty());
    cap_demo.push_str("filling up");
    println!("After push - Capacity: {}, Length: {}", cap_demo.capacity(), cap_demo.len());

    // ──────────────────────────────────────────────
    // 8. &str (STRING LITERALS AND BORROWED SLICES)
    // ──────────────────────────────────────────────
    println!("\n═══ &str Details ═══");

    let literal: &str = "I'm a string literal, stored in the binary";
    let from_string: &str = &s1[..]; // Borrowing entire String

    println!("Literal: {literal}");
    println!("From String: {from_string}");

    // &str is a fat pointer: [ptr, len] = 16 bytes on 64-bit
    println!("Size of &str: {} bytes", std::mem::size_of::<&str>());
    println!("Size of String: {} bytes", std::mem::size_of::<String>());

    // ──────────────────────────────────────────────
    // 9. String vs &str PARAMETER CHOICE
    // ──────────────────────────────────────────────
    println!("\n═══ Parameter Choice ═══");

    // Use &str for function parameters when you only need to read:
    print_me("string literal");
    print_me(&String::from("owned String via &str"));

    // ──────────────────────────────────────────────
    // 10. SUMMARY
    // ──────────────────────────────────────────────
    println!("\n═══ Summary ═══");
    println!("✓ String: owned, heap-allocated, growable UTF-8");
    println!("✓ &str: borrowed string slice (fat pointer: ptr + len)");
    println!("✓ Create: String::from(), .to_string(), .to_owned(), String::new()");
    println!("✓ Push: push_str(&str), push(char)");
    println!("✓ Concat: + operator (moves LHS), format!(...)");
    println!("✓ No indexing: UTF-8 is variable width");
    println!("✓ Iterate: .chars() for chars, .bytes() for bytes");
    println!("✓ Slice safely: string.get(range) returns Option");
    println!("✓ Parameters: prefer &str for read-only access");
}

/// Best practice: accept &str (can take String ref or literal).
fn print_me(s: &str) {
    println!("print_me got: {s}");
}
