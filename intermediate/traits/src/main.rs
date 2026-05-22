// ============================================================================
// Rust Traits — Complete Demonstration
// ============================================================================
//
// This file demonstrates ALL major trait concepts in Rust.
// Read top-to-bottom — each section builds on the previous.

// ============================================================================
// SECTION 1: Defining a Trait
// ============================================================================
//
// A trait defines a set of method signatures that types can implement.
// Think of it like an interface in other languages, but more powerful.

/// A trait for things that can make a sound.
trait Speak {
    /// Return the sound as a string.
    fn speak(&self) -> String;

    /// Default implementation — types can override or use this.
    fn greet(&self) -> String {
        format!("{} ... I say hello.", self.speak())
    }
}

// ============================================================================
// SECTION 2: Implementing Traits for Types
// ============================================================================

struct Dog {
    name: String,
    breed: String,
}

struct Cat {
    name: String,
    lives_left: u8,
}

impl Speak for Dog {
    fn speak(&self) -> String {
        format!("{} says: Woof!", self.name)
    }
    // greet() uses the default implementation
}

impl Speak for Cat {
    fn speak(&self) -> String {
        format!("{} says: Meow!", self.name)
    }

    // Override the default
    fn greet(&self) -> String {
        format!("{} purrs and rubs against your leg.", self.name)
    }
}

// ============================================================================
// SECTION 3: Derivable Traits
// ============================================================================
//
// Rust can auto-implement certain traits using #[derive(...)].
// Common derivable traits:

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    x: i32,
    y: i32,
}

// Debug    -> {:?} formatting, "{:?}" for debug output
// Clone    -> .clone() method
// Copy     -> implicit bitwise copy (only for types that fit on stack)
// PartialEq -> == and != comparisons
// Eq       -> total equality (no NaN-like values)
// Hash     -> can be used in HashMap/HashSet keys

// ============================================================================
// SECTION 4: Trait Bounds
// ============================================================================
//
// Trait bounds constrain generic type parameters.

/// Generic function — T must implement Speak.
fn make_it_speak<T: Speak>(thing: &T) {
    println!("  {}", thing.speak());
}

/// Multiple bounds using + syntax.
fn debug_and_speak<T: Speak + std::fmt::Debug>(thing: &T) {
    println!("  DEBUG: {:?}", thing);
    println!("  SPEAK: {}", thing.speak());
}

// Note: Point implements Speak? No. But if we wanted:
// impl Speak for Point { ... }

// But Point also has Debug, so we can use debug_and_speak if it had Speak.

// ============================================================================
// SECTION 5: Where Clauses
// ============================================================================
//
// For complex bounds, use `where` — it's cleaner.

fn process_animal<T>(animal: &T)
where
    T: Speak + std::fmt::Debug,
{
    println!("  PROCESSING: {:?}", animal);
    println!("  SOUND: {}", animal.speak());
}

// ============================================================================
// SECTION 6: Returning Types that Implement Traits (impl Trait)
// ============================================================================

/// Return some type that implements Speak — caller only knows the trait.
/// NOTE: This only works if you return ONE concrete type from each path.
fn get_animal(kind: &str) -> impl Speak {
    if kind == "dog" {
        Dog {
            name: "Buddy".into(),
            breed: "Golden Retriever".into(),
        }
    } else {
        Dog {
            name: "Default".into(),
            breed: "Mixed".into(),
        }
    }
    // ^ Both arms return Dog — that's fine.
    // If one arm returned Dog and the other Cat, it wouldn't compile.
    // For that, you need trait objects (SECTION 7).
}

// ============================================================================
// SECTION 7: Trait Objects (dyn Trait, Dynamic Dispatch)
// ============================================================================
//
// Trait objects use dynamic dispatch (vtable lookup at runtime).
// Useful when you need heterogeneous collections or runtime polymorphism.

/// A vector of trait objects — each element can be a different concrete type.
fn animal_chorus(animals: &[Box<dyn Speak>]) {
    for animal in animals {
        println!("  CHORUS: {}", animal.speak());
    }
}

// ============================================================================
// SECTION 8: Associated Types
// ============================================================================
//
// Associated types connect a type to a trait.
// Famous example: Iterator has associated type Item.

/// A custom iterator-like trait with an associated type.
trait Container {
    type Item;

    fn get(&self, index: usize) -> Option<&Self::Item>;
    fn len(&self) -> usize;
}

struct MyVec<T> {
    items: Vec<T>,
}

impl<T> Container for MyVec<T> {
    type Item = T;

    fn get(&self, index: usize) -> Option<&T> {
        self.items.get(index)
    }

    fn len(&self) -> usize {
        self.items.len()
    }
}

// ============================================================================
// SECTION 9: Supertraits (Trait Inheritance)
// ============================================================================
//
// One trait can require another trait as a "super" — like inheritance.

/// Anything that can speak must also be displayable.
trait FormattedSpeak: Speak + std::fmt::Debug {
    fn speak_formatted(&self) -> String {
        format!("[{}] says: {}", self.speak(), self.speak())
    }
}

// Implement FormattedSpeak for Dog (requires Dog: Speak + Debug)
impl std::fmt::Debug for Dog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Dog {{ name: {}, breed: {} }}", self.name, self.breed)
    }
}

impl FormattedSpeak for Dog {}

// ============================================================================
// SECTION 10: Fully Qualified Syntax
// ============================================================================
//
// When multiple traits have same method name, use fully qualified syntax:
// <Type as Trait>::method(...)

trait Eat {
    fn act(&self) -> String;
}

trait Sleep {
    fn act(&self) -> String;
}

struct Bear;

impl Eat for Bear {
    fn act(&self) -> String {
        "Eating salmon".into()
    }
}

impl Sleep for Bear {
    fn act(&self) -> String {
        "Sleeping in cave".into()
    }
}

impl Bear {
    // Inherent method — same name as trait methods
    fn act(&self) -> String {
        "Being a bear".into()
    }
}

fn demonstrate_fully_qualified() {
    let bear = Bear;

    // Inherent method wins by default
    println!("  bear.act()     = {}", bear.act());

    // Disambiguate with fully qualified syntax
    println!("  <Bear as Eat>::act()    = {}", <Bear as Eat>::act(&bear));
    println!("  <Bear as Sleep>::act()   = {}", <Bear as Sleep>::act(&bear));
}

// ============================================================================
// SECTION 11: Orphan Rule & Coherence
// ============================================================================
//
// ORPHAN RULE:
//   You can implement a trait for a type only if EITHER
//   the trait OR the type is defined in the current crate.
//
//   WHY? Prevents conflicting implementations across crates.
//   Example: You CANNOT do `impl Display for Vec<T>` in your crate
//   because both Display and Vec are foreign.
//
// COHERENCE:
//   Rust ensures there's at most one implementation of a trait for a type.
//   This enables soundness: the compiler always knows which impl to use.

// ============================================================================
// SECTION 12: Generics vs Trait Objects — When to Use What
// ============================================================================
//
// GENERICS (impl Trait / <T: Trait>):
//   + Static dispatch — faster (no vtable overhead)
//   + Can be inlined — better optimization
//   + Works with traits that aren't object-safe
//   - Monomorphization — larger binary
//   - Each concrete type gets separate code
//   - All types must be known at compile time
//   USE WHEN: performance critical, single type per callsite, trait object unsafe
//
// TRAIT OBJECTS (dyn Trait):
//   + Dynamic dispatch — single code path
//   + Heterogeneous collections (Vec<Box<dyn Trait>>)
//   + Smaller binary (no monomorphization)
//   - Runtime overhead (vtable lookup)
//   - Cannot inline across dispatch boundary
//   - Only object-safe traits (no Sized requirement, no associated fns returning Self)
//   USE WHEN: heterogeneous collections, runtime polymorphism needed,
//             reducing binary size

// ============================================================================
// MAIN — Run Everything
// ============================================================================

fn main() {
    println!();
    println!("===================================================================");
    println!("RUST TRAITS — COMPREHENSIVE DEMONSTRATION");
    println!("===================================================================");
    println!();

    // ------------------------------------------------------------------
    // Basic trait implementation
    // ------------------------------------------------------------------
    println!("--- Basic Traits ---");
    let dog = Dog {
        name: "Rex".into(),
        breed: "German Shepherd".into(),
    };
    let cat = Cat {
        name: "Whiskers".into(),
        lives_left: 7,
    };

    println!("  Dog: {}", dog.speak());
    println!("  Dog: {}", dog.greet());
    println!("  Cat: {}", cat.speak());
    println!("  Cat: {}", cat.greet());

    // ------------------------------------------------------------------
    // Derivable traits
    // ------------------------------------------------------------------
    println!();
    println!("--- Derivable Traits ---");
    let p1 = Point { x: 10, y: 20 };
    let p2 = p1; // Copy (p1 still valid)
    println!("  p1: {:?}", p1);
    println!("  p1 == p2: {}", p1 == p2); // PartialEq

    // ------------------------------------------------------------------
    // Trait bounds
    // ------------------------------------------------------------------
    println!();
    println!("--- Trait Bounds ---");
    make_it_speak(&dog);
    process_animal(&dog);

    // ------------------------------------------------------------------
    // impl Trait return
    // ------------------------------------------------------------------
    println!();
    println!("--- impl Trait Return ---");
    let animal = get_animal("dog");
    println!("  Got animal: {}", animal.speak());

    // ------------------------------------------------------------------
    // Trait objects
    // ------------------------------------------------------------------
    println!();
    println!("--- Trait Objects (Dynamic Dispatch) ---");
    let animals: Vec<Box<dyn Speak>> = vec![
        Box::new(Dog {
            name: "Fido".into(),
            breed: "Poodle".into(),
        }),
        Box::new(Cat {
            name: "Mittens".into(),
            lives_left: 9,
        }),
    ];
    animal_chorus(&animals);

    // ------------------------------------------------------------------
    // Associated types
    // ------------------------------------------------------------------
    println!();
    println!("--- Associated Types ---");
    let myvec = MyVec {
        items: vec![1, 2, 3, 4, 5],
    };
    println!("  Container length: {}", myvec.len());
    if let Some(val) = myvec.get(2) {
        println!("  Item at index 2: {}", val);
    }

    // ------------------------------------------------------------------
    // Supertraits
    // ------------------------------------------------------------------
    println!();
    println!("--- Supertraits ---");
    println!("  {}", dog.speak_formatted());

    // ------------------------------------------------------------------
    // Fully qualified syntax
    // ------------------------------------------------------------------
    println!();
    println!("--- Fully Qualified Syntax ---");
    demonstrate_fully_qualified();

    // ------------------------------------------------------------------
    // Concept summary
    // ------------------------------------------------------------------
    println!();
    println!("===================================================================");
    println!("CONCEPT SUMMARY");
    println!("===================================================================");
    println!("  Trait Definition      : trait Name {{ fn method(&self); }}");
    println!("  Implementation       : impl Trait for Type {{ ... }}");
    println!("  Trait Bound          : fn f<T: Trait>(x: T)");
    println!("  where Clause         : fn f<T>(x: T) where T: Trait");
    println!("  Multiple Bounds      : T: Trait1 + Trait2");
    println!("  impl Trait (return)  : fn f() -> impl Trait");
    println!("  Trait Objects        : Box<dyn Trait>, &dyn Trait");
    println!("  Associated Types     : trait Tr {{ type Assoc; }}");
    println!("  Supertraits          : trait Sub: Super {{ }}");
    println!("  Fully Qualified      : <Type as Trait>::method(...)");
    println!("  Derive               : #[derive(Debug, Clone, ...)]");
    println!("  Orphan Rule          : impl Trait for Type must be in same crate as Trait or Type.");
    println!("  Coherence            : No conflicting trait impls allowed.");
    println!("===================================================================");
    println!();
}
