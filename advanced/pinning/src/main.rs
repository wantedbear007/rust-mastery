// ============================================================================
// Pin: Understanding Pinning in Rust
// ============================================================================
//
// Pin is a foundational concept in Rust's async ecosystem. It guarantees
// that a value WON'T MOVE in memory after it's been pinned. This is critical
// for self-referential structs (like async state machines).
//
// Why is pinning needed?
//
//   When an async function has a local variable that is BORROWED across a
//   .await point, the compiler generates a self-referential struct (the
//   generated Future). If this struct were moved, the internal pointers
//   would dangle.
//
//   before .await:          after move:
//   ┌────────────────────┐  ┌────────────────────┐
//   │ Future state       │  │ Future state (COPY)│
//   │ buffer: [data]     │  │ buffer: [data]     │
//   │ ptr → buffer       │  │ ptr → OLD buffer ← DANGLING!
//   └────────────────────┘  └────────────────────┘
//
// Pin guarantees: the value at a specific memory address will not move.

use std::marker::PhantomPinned;
use std::pin::Pin;

// ═══════════════════════════════════════════════════════════════════════════
// 1. Pin<Box<T>> (Heap-Pinned)
// ═══════════════════════════════════════════════════════════════════════════
// The simplest way to pin: allocate on the heap and never move it.
// Box::pin() creates a Pin<Box<T>>.

/// A simple struct that is pinned on the heap.
struct HeapPinned {
    value: i32,
}

fn demo_pin_box() {
    println!();
    println!("═══ Pin<Box<T>> (Heap-Pinned) ═══");
    println!("Box::pin allocates on the heap and prevents moves.");

    // Create a heap-pinned value.
    let pinned: Pin<Box<HeapPinned>> = Box::pin(HeapPinned { value: 42 });

    // Access fields via Pin's Deref implementation.
    println!("  Value: {}", pinned.value);

    // Can't move out of a Pin<Box<T>>.
    // let moved = *pinned; // ERROR: cannot move out of dereference of Pin<Box<...>>

    // But we CAN get a Pin<&T> from Pin<Box<T>> (reborrow).
    let ref_pinned: Pin<&HeapPinned> = pinned.as_ref();
    println!("  As Pin<&T>: value = {}", ref_pinned.value);

    println!("  Pin<Box<T>> is the simplest pinning approach.");
    println!("  Use when you need heap allocation anyway.");
}

// ═══════════════════════════════════════════════════════════════════════════
// 2. Pin<&mut T> (Stack-Pinned)
// ═══════════════════════════════════════════════════════════════════════════
// Pin a value on the stack using Pin::new(&mut val).
// For Unpin types, Pin::new is safe. For !Unpin, you'd need unsafe.
// Stack pinning is more efficient than Box::pin (no heap allocation).

fn demo_pin_mut() {
    println!();
    println!("═══ Pin<&mut T> (Stack-Pinned) ═══");
    println!("Stack pinning is more efficient - no heap allocation.");
    println!("For Unpin types, Pin::new(&mut val) is safe.");
    println!("For !Unpin types, unsafe Pin::new_unchecked is needed.");

    // For Unpin types (like i32), Pin::new is safe.
    let mut val = HeapPinned { value: 99 };
    let pinned: Pin<&mut HeapPinned> = Pin::new(&mut val);

    // Access via Deref.
    println!("  Stack-pinned value: {}", pinned.value);

    // We can get a Pin<&T> from Pin<&mut T>.
    let ref_pinned: Pin<&HeapPinned> = pinned.as_ref();
    println!("  As Pin<&T>: {}", ref_pinned.value);

    println!();
    println!("  For !Unpin types, use Box::pin or unsafe Pin::new_unchecked");
    println!("  Example: let pinned = unsafe {{ Pin::new_unchecked(&mut val) }};");
}

// ═══════════════════════════════════════════════════════════════════════════
// 3. Self-Referential Struct (Why Pinning is Needed)
// ═══════════════════════════════════════════════════════════════════════════
//
// A self-referential struct holds a pointer to ITS OWN data.
// If the struct moves, the pointer becomes dangling.
// Pin prevents this.

/// A self-referential struct. It owns a String and holds a pointer into its
/// internal buffer. Marked !Unpin so Pin guarantees apply.
#[derive(Debug)]
struct SelfReferential {
    label: String,
    /// Pointer into self.label's internal buffer.
    /// This is only valid if the struct is PINNED.
    self_ptr: *const u8,
    /// PhantomPinned makes this type !Unpin, so the compiler won't
    /// auto-generate an Unpin impl.
    _marker: PhantomPinned,
}

impl SelfReferential {
    /// Creates a new self-referential struct, pinned on the heap.
    fn new(label: String) -> Pin<Box<Self>> {
        let mut sr = Box::pin(SelfReferential {
            self_ptr: std::ptr::null(),
            label,
            _marker: PhantomPinned,
        });

        // SAFETY: We know the struct is pinned (Box::pin).
        // We get a mutable reference via Pin::get_unchecked_mut.
        // This is UNSAFE because it breaks the Pin contract if we move
        // the value afterward - but we won't because it's pinned.
        let ptr = sr.label.as_ptr();
        unsafe {
            let mut_ref = Pin::as_mut(&mut sr);
            Pin::get_unchecked_mut(mut_ref).self_ptr = ptr;
        }

        sr
    }

    /// Returns a reference to the internal data via the saved pointer.
    fn get_via_ptr(self: Pin<&Self>) -> &str {
        // SAFETY: The struct is pinned, so self.self_ptr is still valid.
        // We know it points into self.label which is still alive.
        let len = self.label.len();
        unsafe {
            let slice = std::slice::from_raw_parts(self.self_ptr, len);
            std::str::from_utf8_unchecked(slice)
        }
    }

    /// Returns the label directly (no pointer involved).
    fn get_label(self: Pin<&Self>) -> &str {
        self.get_ref().label.as_str()
    }
}

fn demo_self_referential() {
    println!();
    println!("═══ Self-Referential Struct ═══");
    println!("A struct that holds a pointer to its own data.");
    println!("Without Pin, moving this struct would invalidate the pointer.");
    println!();

    let sr = SelfReferential::new("Hello, self-reference!".into());

    // Access via both the field and the internal pointer.
    println!("  label: {}", Pin::as_ref(&sr).get_label());
    println!("  via self_ptr: {}", Pin::as_ref(&sr).get_via_ptr());

    // Both should be the same.
    assert_eq!(
        Pin::as_ref(&sr).get_label(),
        Pin::as_ref(&sr).get_via_ptr()
    );
    println!("  ✅ Both access methods agree!");
    println!();
    println!("  The struct CANNOT be moved, so the pointer is always valid.");
    println!("  Try uncommenting the move below to see the compiler error.");
    // let _moved = *sr; // COMPILE ERROR: cannot move out of Pin<Box<Self>>
}

// ═══════════════════════════════════════════════════════════════════════════
// 4. Pin Projection (Safely Accessing Fields)
// ═══════════════════════════════════════════════════════════════════════════
//
// Pin projection: accessing a PINNED field of a PINNED struct.
// This is tricky because you must ensure the field doesn't move when
// accessed through a Pin.

/// A struct where we want to project Pin access to one field.
struct WithField {
    /// This field is projected: we want Pin access to it.
    pinned_field: String,
    /// This field is NOT projected: normal &mut access is fine.
    unpinned_field: u32,
}

impl WithField {
    /// Project Pin<&mut Self> to Pin<&mut String> on the pinned_field.
    /// SAFETY: The pinned_field is not moved when we access it through Pin.
    fn pinned_field(self: Pin<&mut Self>) -> Pin<&mut String> {
        // SAFETY: We're projecting to a SINGLE field that we know won't
        // be moved when accessed through Pin. The field is not self-referential
        // here, but we're demonstrating the projection pattern.
        unsafe { self.map_unchecked_mut(|s| &mut s.pinned_field) }
    }

    /// Non-projected access to the unpinned field.
    /// For Unpin fields, we can just use &mut normally.
    fn unpinned_field(self: Pin<&mut Self>) -> &mut u32 {
        // SAFETY: unpinned_field is Unpin and can be moved safely.
        unsafe { &mut self.get_unchecked_mut().unpinned_field }
    }
}

fn demo_pin_projection() {
    println!();
    println!("═══ Pin Projection ═══");
    println!("Pin projection allows accessing PINNED fields of a PINNED struct.");

    let mut wf = WithField {
        pinned_field: "projected".into(),
        unpinned_field: 7,
    };
    let mut pinned = Pin::new(&mut wf);

    // Access the pinned field through projection.
    let projected: Pin<&mut String> = pinned.as_mut().pinned_field();
    println!("  Pinned field (via projection): {projected}");

    // Modify via the Pin.
    // projected.push_str("!"); // Would need Pin::as_mut - left as exercise.

    // Access the unpinned field normally.
    let val = pinned.as_mut().unpinned_field();
    println!("  Unpinned field: {val}");

    println!();
    println!("  Pin projection is used extensively in async state machines");
    println!("  to access individual fields of a pinned future.");
}

// ═══════════════════════════════════════════════════════════════════════════
// 5. Unpin Trait (Most Types are Unpin)
// ═══════════════════════════════════════════════════════════════════════════
//
// Most types in Rust are `Unpin` - they can be moved even when pinned.
// Only types like SelfReferential (with PhantomPinned) are !Unpin.
//
// For Unpin types, Pin<&mut T> behaves exactly like &mut T.
// You can safely move out of a Pin<&mut T> if T: Unpin.

fn demo_unpin() {
    println!();
    println!("═══ Unpin Trait ═══");
    println!("MOST types are Unpin (can move even when pinned).");
    println!("Only SelfReferential / PhantomPinned types are !Unpin.");
    println!();

    // i32 is Unpin
    let mut x = 42i32;
    let pinned = Pin::new(&mut x);
    // For Unpin types, Pin has get_mut() which returns &mut T.
    let x_ref: &mut i32 = Pin::get_mut(pinned);
    *x_ref = 100;
    println!("  Unpin (i32): modified through Pin::get_mut = {x_ref}");

    // String is Unpin
    let mut s = String::from("hello");
    let pinned = Pin::new(&mut s);
    let s_ref: &mut String = Pin::get_mut(pinned);
    s_ref.push_str(", world");
    println!("  Unpin (String): {s_ref}");

    println!();
    println!("  For Unpin types, Pin adds NO restrictions.");
    println!("  Pin only matters for !Unpin types (like async futures).");
}

// ═══════════════════════════════════════════════════════════════════════════
// 6. !Unpin Types (Why Async Generators Need Pinning)
// ═══════════════════════════════════════════════════════════════════════════
//
// The Future generated by an async block contains:
//   - All local variables (including those borrowed across .await)
//   - A state enum (which state the state machine is in)
//
// If a local variable is BORROWED across .await, the compiler creates
// a self-referential struct. This struct is !Unpin, which is why
// async functions return Pin<Box<dyn Future>> or impl Future.

fn demo_not_unpin() {
    println!();
    println!("═══ !Unpin Types ═══");
    println!("Types with PhantomPinned are !Unpin.");
    println!("They CANNOT be moved after they're pinned.");

    let sr = SelfReferential::new("!Unpin demo".into());

    // Pin<Box<SelfReferential>> - we can't move out.
    // sr is !Unpin, so DerefMut is NOT available.
    println!("  SelfReferential is !Unpin (has PhantomPinned)");

    // Verify the type is !Unpin at the trait level.
    fn check_unpin<T: Unpin>() { println!("  T: Unpin"); }
    fn check_not_unpin<T: ?Sized>() { println!("  T: !Unpin (or unknown)"); }

    // At compile time: which one compiles?
    // check_unpin::<SelfReferential>(); // COMPILE ERROR: SelfReferential is not Unpin
    // We can't call check_unpin because it won't compile.
    // Instead, we just know from PhantomPinned that it's !Unpin.
    println!("  ✅ PhantomPinned makes the type !Unpin");
    println!();
    println!("  All async state machines that borrow across .await");
    println!("  are !Unpin. This is why Pin is fundamental to async Rust.");
}

// ═══════════════════════════════════════════════════════════════════════════
// 7. Pin Guarantees: The Value Will Not Move
// ═══════════════════════════════════════════════════════════════════════════
//
// The Pin contract:
//   For a `Pin<P>` where P: Deref<Target = T>:
//   - If T: !Unpin, the value at the target address will NEVER be moved
//     out of that address for the lifetime of the Pin.
//   - If T: Unpin, Pin behaves like a normal reference (no guarantee).
//
// This guarantee is maintained by:
//   1. No safe way to get &mut T from Pin<&T> (if T: !Unpin)
//   2. Pin<Box<T>>: Box::pin prevents moves
//   3. Pin<&mut T>: borrow checker prevents moves
//   4. Drop guarantee: the value is dropped in place

fn demo_pin_guarantees() {
    println!();
    println!("═══ Pin Guarantees ═══");
    println!("Pin guarantees a !Unpin value will NOT MOVE.");

    println!();
    println!("  How Pin prevents moves:");

    println!("  1. Pin<Box<T>>:");
    println!("     - Value is heap-allocated");
    println!("     - Box::pin returns Pin<Box<T>>");
    println!("     - Can't call deref_mut() because Pin blocks it for !Unpin");

    println!();
    println!("  2. Pin<&mut T> (stack-pinned):");
    println!("     - Value is on the stack");
    println!("     - pin!() macro ensures it won't move");
    println!("     - Borrow checker prevents moving the containing scope");

    println!();
    println!("  3. Drop guarantee:");
    println!("     - The pinned value is DROPPED IN PLACE");
    println!("     - Drop::drop takes &mut self, but Pin ensures");
    println!("       the value is not moved before dropping");

    println!();
    println!("  Breaking Pin (requires unsafe):");
    println!("    - Pin::get_unchecked_mut() (unsafe)");
    println!("    - Moving a !Unpin value after pinning is UNDEFINED BEHAVIOR");
}

// ═══════════════════════════════════════════════════════════════════════════
// MAIN
// ═══════════════════════════════════════════════════════════════════════════

fn main() {
    println!("═══ Pin: Understanding Pinning in Rust ═══");
    println!("This module demonstrates Pin, pin projections, self-referential");
    println!("structs, Unpin/!Unpin, and why pinning matters for async Rust.");

    demo_pin_box();
    demo_pin_mut();
    demo_self_referential();
    demo_pin_projection();
    demo_unpin();
    demo_not_unpin();
    demo_pin_guarantees();

    println!();
    println!("═══ Summary ═══");
    println!("✓ Pin<Box<T>>: heap-pinned, simple, always works");
    println!("✓ Pin<&mut T>: stack-pinned via pin!(), no heap alloc");
    println!("✓ Self-referential structs: WHY pinning exists");
    println!("✓ Pin projection: accessing pinned fields safely");
    println!("✓ Unpin: most types can move even when pinned");
    println!("✓ !Unpin: PhantomPinned makes types immovable after pin");
    println!("✓ Pin guarantees: value NEVER moves after pinning");
    println!("✓ Pinning is essential for async state machines");
}
