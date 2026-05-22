//! # Borrowing and References in Rust
//!
//! Borrowing allows you to access a value without taking ownership.
//! References come in two flavors:
//!
//! - **Shared references** (`&T`): many readers, no mutation
//! - **Mutable references** (`&mut T`): one exclusive writer
//!
//! ## The Borrowing Rules:
//! 1. At any time, you can have **either** one mutable reference **or**
//!    any number of shared references (but not both).
//! 2. References must always be **valid** (no dangling references).
//!
//! ## Reference Relationship Diagram:
//!
//! ```text
//! owner: String
//! +-----------+----------+--------+
//! |  ptr      |  len     |  cap   |
//! +----|------+----------+--------+
//!      |
//!      v
//! +----------+----------+--...--+
//! | 'H' | 'e' | 'l' | 'l' | 'o' |  <- heap
//! +----------+----------+--...--+
//!      ^
//!      |
//! &s (shared ref): [ptr to s's ptr area]
//!
//! &mut s (mutable ref): [ptr to s's ptr area]  <- exclusive access
//! ```

fn main() {
    // ──────────────────────────────────────────────
    // 1. SHARED REFERENCES (&T) - IMMUTABLE BORROW
    // ──────────────────────────────────────────────
    println!("═══ Shared References (&T) ═══");

    let s = String::from("hello");
    let r1 = &s; // Borrow s (immutably)
    let r2 = &s; // Multiple shared borrows are OK

    println!("r1: {r1}, r2: {r2}"); // Both can read

    // s.push_str("!"); // COMPILE ERROR: can't mutate while borrowed
    // The immutable borrows are still alive above!

    // After the last use of r1 and r2, s can be used again:
    println!("s is still owned by us: {s}"); // OK now

    // ──────────────────────────────────────────────
    // 2. MUTABLE REFERENCES (&mut T)
    // ──────────────────────────────────────────────
    println!("\n═══ Mutable References (&mut T) ═══");

    let mut t = String::from("world");
    let r3 = &mut t; // Mutable borrow (exclusive write access)

    r3.push_str("!");
    println!("r3 mutated the string: {r3}");

    // println!("{t}"); // COMPILE ERROR: t is mutably borrowed by r3
    // r3 is still alive!

    // r3 goes out of scope here (last use), so t is accessible again:
    println!("t is accessible again: {t}");

    // ──────────────────────────────────────────────
    // 3. THE RULES: ONE MUT XOR MANY SHARED
    // ──────────────────────────────────────────────
    println!("\n═══ The Rules (One Mut XOR Many Shared) ═══");

    let mut data = String::from("rules");

    let shared1 = &data;  // OK: shared borrow
    let shared2 = &data;  // OK: multiple shared
    println!("shared1: {shared1}, shared2: {shared2}");

    // let mut_borrow = &mut data; // COMPILE ERROR: already immutably borrowed

    // After shared1 and shared2 are done:
    println!("data still ours: {data}");

    let mut_borrow = &mut data; // OK now
    mut_borrow.push_str(" are clear");
    println!("mut_borrow: {mut_borrow}");

    // ──────────────────────────────────────────────
    // 4. REFERENCE SCOPE (NLL - NON-LEXICAL LIFETIMES)
    // ──────────────────────────────────────────────
    println!("\n═══ NLL (Non-Lexical Lifetimes) ═══");
    // The borrow checker tracks when a reference is *last used*,
    // not just when the block ends.

    let mut greeting = String::from("hi");

    let r = &greeting;           // shared borrow starts
    println!("r: {r}");          // last use of r → borrow ends here

    // The borrow ends at the last use, so this is OK:
    greeting.push_str(" there"); // mutable use (allowed because r is done)
    println!("greeting: {greeting}");

    // ──────────────────────────────────────────────
    // 5. DANGLING REFERENCES (PREVENTED BY COMPILER)
    // ──────────────────────────────────────────────
    println!("\n═══ Dangling References (Prevented) ═══");
    // The following function would NOT compile:
    // fn dangle() -> &String {
    //     let s = String::from("hello");
    //     &s  // ERROR: returns reference to local variable
    // }  // s is dropped, so the reference would dangle.

    // Instead, return the String itself (move ownership):
    let owned = no_dangle();
    println!("Ownership moved: {owned}");

    // ──────────────────────────────────────────────
    // 6. BORROWING IN FUNCTIONS
    // ──────────────────────────────────────────────
    println!("\n═══ Borrowing in Functions ═══");

    let mystr = String::from("borrow me");

    // Pass a reference: ownership is NOT transferred
    print_length(&mystr);

    // mystr is still ours:
    println!("After function, mystr: {mystr}");

    // Mutable borrow in function:
    let mut editable = String::from("edit");
    add_exclamation(&mut editable);
    println!("After add_exclamation: {editable}");

    // ──────────────────────────────────────────────
    // 7. REBORROWING
    // ──────────────────────────────────────────────
    println!("\n═══ Reborrowing ═══");

    let mut original = String::from("reborrow");

    let mut_ref = &mut original;      // mutable borrow
    let reborrow = &*mut_ref;         // reborrow as shared (&String)
    // Or: let reborrow = &mut *mut_ref; // reborrow as mutable

    println!("reborrow (shared view): {reborrow}");
    mut_ref.push_str(" example");     // use mut_ref after reborrow is done
    println!("mut_ref used again: {mut_ref}");

    // ──────────────────────────────────────────────
    // 8. BORROW CHECKER ERROR EXAMPLES (COMMENTED)
    // ──────────────────────────────────────────────
    println!("\n═══ Common Borrow Checker Errors (see comments) ═══");

    // ERROR 1: Use after move
    // let a = String::from("a");
    // let b = a;
    // println!("{a}"); // ERROR: a was moved to b

    // ERROR 2: Mutable borrow overlapping with shared
    // let mut c = String::from("c");
    // let r = &c;
    // let m = &mut c; // ERROR: can't borrow c as mutable while shared
    // println!("{r}");

    // ERROR 3: Dangling reference
    // fn dangle() -> &String {
    //     let s = String::from("hello");
    //     &s
    // }

    // ERROR 4: Can't mutate while borrowed
    // let mut d = String::from("d");
    // let r = &d;
    // d.push_str("!"); // ERROR: can't mutate d while borrowed
    // println!("{r}");

    println!("(All errors are commented out; uncomment to see them.)");

    // ──────────────────────────────────────────────
    // 9. &str (string slice) is also a reference
    // ──────────────────────────────────────────────
    println!("\n═══ &str as Reference ═══");

    let owned_string = String::from("hello world");
    let slice: &str = &owned_string[0..5]; // Borrows a portion
    println!("Slice borrowed from String: {slice}");
    // owned_string is still usable after slice is done:
    println!("Owned string: {owned_string}");

    // ──────────────────────────────────────────────
    // 10. SUMMARY
    // ──────────────────────────────────────────────
    println!("\n═══ Summary ═══");
    println!("✓ `&T` - shared reference: many readers, no mutation");
    println!("✓ `&mut T` - mutable reference: one exclusive writer");
    println!("✓ Rule: one &mut T XOR many &T (never both)");
    println!("✓ NLL: borrows last until their last use, not end of scope");
    println!("✓ Dangling references are prevented at compile time");
    println!("✓ References in functions: no ownership transfer");
}

/// Borrows a String (shared reference), prints its length.
fn print_length(s: &String) {
    println!("Length of '{s}': {}", s.len());
    // s is NOT dropped here; it's just a reference
}

/// Mutates a String through a mutable reference.
fn add_exclamation(s: &mut String) {
    s.push_str("!");
}

/// Returns an owned String instead of a dangling reference.
fn no_dangle() -> String {
    let s = String::from("safe string");
    s // Ownership moves out
}
