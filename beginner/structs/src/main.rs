//! # Structs in Rust
//!
//! A struct (short for "structure") is a custom data type that groups
//! related values together. Rust has three types of structs:
//!
//! 1. **Named-field structs**: each field has a name
//! 2. **Tuple structs**: fields are accessed by position (no names)
//! 3. **Unit structs**: no fields (used for traits, markers)
//!
//! ## Memory layout (named struct):
//!
//! ```text
//! struct User {
//!     name: String,   // 24 bytes (ptr + len + cap)
//!     age: u8,        // 1 byte
//!     active: bool,   // 1 byte
//! }
//!
//! Stack layout (with padding):
//! +------+------+------+------+------+------+------+------+
//! | ptr  | len  | cap  | age  | pad  | pad  | pad  | act  |
//! +------+------+------+------+------+------+------+------+
//! | 8    | 8    | 8    | 1    | 5    | 1    |      |      |
//! +------+------+------+------+------+------+------+------+
//! |<-------- 24 bytes (String) ------>|<-- 8 bytes ------->|
//! Total: 32 bytes (alignment to 8)
//! ```

#[derive(Debug)]
struct User {
    name: String,
    email: String,
    age: u8,
    active: bool,
}

/// Tuple struct: fields are positional.
#[derive(Debug)]
struct Point(i32, i32, i32);

/// Tuple struct with different types.
#[derive(Debug)]
struct Colour(u8, u8, u8, String);

/// Unit struct: no fields. Useful for marker traits or type-level
/// programming (e.g., implementing traits without data).
#[derive(Debug)]
struct Unit;

impl User {
    /// Associated function (no self) - acts like a constructor.
    fn new(name: String, email: String, age: u8) -> User {
        User { name, email, age, active: true }
    }

    /// Method: takes &self (shared reference to the struct).
    fn greeting(&self) -> String {
        format!("Hi, I'm {} ({})", self.name, self.email)
    }

    /// Method: takes &mut self (mutable reference).
    fn deactivate(&mut self) {
        self.active = false;
    }

    /// Method: consumes self.
    fn consume(self) {
        println!("Consumed user: {:?}", self);
    }
}

/// Multiple impl blocks are allowed.
impl User {
    fn is_active(&self) -> bool {
        self.active
    }
}

impl Point {
    fn origin() -> Point {
        Point(0, 0, 0)
    }

    fn distance_from_origin(&self) -> f64 {
        ((self.0.pow(2) + self.1.pow(2) + self.2.pow(2)) as f64).sqrt()
    }
}

fn main() {
    // ──────────────────────────────────────────────
    // 1. CREATING INSTANCES
    // ──────────────────────────────────────────────
    println!("═══ Creating Struct Instances ═══");

    let mut user1 = User {
        name: String::from("Alice"),
        email: String::from("alice@example.com"),
        age: 30,
        active: true,
    };

    println!("User1: {:?}", user1);

    // Using associated function as constructor:
    let user2 = User::new(
        String::from("Bob"),
        String::from("bob@example.com"),
        25,
    );
    println!("User2: {:?}", user2);

    // ──────────────────────────────────────────────
    // 2. FIELD ACCESS
    // ──────────────────────────────────────────────
    println!("\n═══ Field Access ═══");

    println!("user1.name: {}", user1.name);
    println!("user1.email: {}", user1.email);
    println!("user1.age: {}", user1.age);
    println!("user1.active: {}", user1.active);

    // ──────────────────────────────────────────────
    // 3. MUTABLE INSTANCES
    // ──────────────────────────────────────────────
    println!("\n═══ Mutable Instances ═══");

    user1.age = 31;
    user1.email = String::from("alice@newdomain.com");
    println!("After mutation: {:?}", user1);

    // Method call with &mut self:
    user1.deactivate();
    println!("After deactivate: {:?}", user1);

    // ──────────────────────────────────────────────
    // 4. STRUCT UPDATE SYNTAX (..)
    // ──────────────────────────────────────────────
    println!("\n═══ Struct Update Syntax ═══");

    let user3 = User {
        name: String::from("Charlie"),
        email: String::from("charlie@example.com"),
        ..user1 // Fill remaining fields from user1
    };
    println!("User3 (from user1): {:?}", user3);
    // Note: user1.name and user1.email were MOVED to user3
    // user1.age and user1.active are Copy (u8, bool) so still usable
    println!("user1.age still valid: {}", user1.age);
    // println!("user1.name: {}", user1.name); // ERROR: moved

    // ──────────────────────────────────────────────
    // 5. DESTRUCTURING
    // ──────────────────────────────────────────────
    println!("\n═══ Destructuring ═══");

    let User { name, email, age, active } = user3;
    println!("Destructured - name: {name}, email: {email}, age: {age}, active: {active}");

    // ──────────────────────────────────────────────
    // 6. TUPLE STRUCTS
    // ──────────────────────────────────────────────
    println!("\n═══ Tuple Structs ═══");

    let p1 = Point(1, 2, 3);
    let p2 = Point::origin();
    println!("Point1: {:?}", p1);
    println!("Point2 (origin): {:?}", p2);
    println!("Point1.0 = {}, .1 = {}, .2 = {}", p1.0, p1.1, p1.2);
    println!("Distance from origin: {:.2}", p1.distance_from_origin());

    let red = Colour(255, 0, 0, String::from("Red"));
    println!("Colour: {:?}", red);
    println!("R: {}, G: {}, B: {}", red.0, red.1, red.2);

    // ──────────────────────────────────────────────
    // 7. UNIT STRUCTS
    // ──────────────────────────────────────────────
    println!("\n═══ Unit Structs ═══");

    let unit = Unit;
    println!("Unit struct: {:?}", unit);

    // ──────────────────────────────────────────────
    // 8. METHODS AND ASSOCIATED FUNCTIONS
    // ──────────────────────────────────────────────
    println!("\n═══ Methods & Associated Functions ═══");

    let mut alice = User::new(
        String::from("Alice"),
        String::from("alice@example.com"),
        28,
    );

    // Associated function (constructor): User::new()
    // Method (immutable reference):
    println!("Greeting: {}", alice.greeting());
    println!("Is active: {}", alice.is_active());

    // Method (mutable reference):
    alice.deactivate();
    println!("After deactivate, is active: {}", alice.is_active());

    // Multiple impl blocks work:
    println!("User from multiple impl blocks works");

    // Method consuming self:
    // alice.consume(); // consumes alice
    // println!("{:?}", alice); // ERROR: alice was moved

    // ──────────────────────────────────────────────
    // 9. DEBUG AND DISPLAY TRAITS
    // ──────────────────────────────────────────────
    println!("\n═══ Debug & Display ═══");

    // #[derive(Debug)] provides the {:?} format:
    println!("Debug format: {:?}", user2);

    // Pretty debug:
    println!("Pretty debug: {:#?}", user2);

    // For a custom Display implementation, we'd impl fmt::Display.
    // Since we used #[derive(Debug)], we only get Debug formatting.

    // ──────────────────────────────────────────────
    // 10. SUMMARY
    // ──────────────────────────────────────────────
    println!("\n═══ Summary ═══");
    println!("✓ Named structs: struct User {{ name: String, ... }}");
    println!("✓ Tuple structs: struct Point(i32, i32, i32)");
    println!("✓ Unit structs: struct Unit; (no fields)");
    println!("✓ Field init shorthand: User {{ name, email, ... }}");
    println!("✓ Struct update: User {{ name: String::from(...), ..other }}");
    println!("✓ Methods: fn method(&self) or fn method(&mut self)");
    println!("✓ Associated functions: fn new(...) -> Self (no &self)");
    println!("✓ Destructuring: let User {{ name, .. }} = user;");
    println!("✓ Multiple impl blocks are allowed");
    println!("✓ #[derive(Debug)] for pretty-printing");
}
