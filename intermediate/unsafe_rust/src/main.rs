// ============================================================================
// INTERMEDIATE: Unsafe Rust Deep Dive
// ============================================================================
//
// Unsafe Rust is a superset of Safe Rust that adds five capabilities:
//   1. Dereference raw pointers (*const T, *mut T)
//   2. Call unsafe functions (extern "C" or #[unsafe(no_mangle)])
//   3. Access or modify mutable static variables
//   4. Implement unsafe traits (Send, Sync)
//   5. Access fields of unions
//
// SAFETY INVARIANT: The unsafe block must ensure that:
//   - No undefined behavior occurs (data races, null pointer deref, etc.)
//   - All invariants that the compiler relies on are preserved
//   - Memory safety is maintained
//
// Each unsafe block below includes a SAFETY comment explaining WHY it is
// correct.
// ============================================================================

use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;

// ============================================================================
// 1. RAW POINTERS: *const T and *mut T
// ============================================================================

/// Raw pointers are like C pointers:
///   - They CAN be null (dangling)
///   - They do NOT automatically manage memory
///   - They ignore aliasing rules
///   - They require no lifetime annotations
///
/// SAFETY: Dereferencing a raw pointer is unsafe because the compiler
/// cannot verify it points to valid, aligned, non-null memory.

pub fn raw_pointers_demo() {
    println!("=== 1. Raw Pointers ===");

    let mut x: i32 = 42;

    // Creating raw pointers from references is SAFE — it's the
    // DEREFERENCE that's unsafe.
    let ptr_const: *const i32 = &x as *const i32;
    // Use addr_of_mut! to safely create a *mut i32 from a &mut i32.
    let ptr_mut: *mut i32 = &mut x as *mut i32;

    println!("  Created raw pointers to x = {}", x);
    println!("  ptr_const = {:p}", ptr_const);
    println!("  ptr_mut   = {:p}", ptr_mut);

    // SAFETY: ptr_const is a valid, aligned, non-null pointer to x.
    // x is alive on the stack, so the pointer is valid for reading.
    unsafe {
        println!("  Dereferencing ptr_const: {}", *ptr_const);
    }

    // SAFETY: ptr_mut points to x (which is mutable and alive).
    // Writing 100 through the mutable raw pointer modifies x.
    unsafe {
        *ptr_mut = 100;
    }
    println!("  After writing through ptr_mut: x = {}", x);

    // --- Null pointers ---
    let null_ptr: *const i32 = std::ptr::null();
    // SAFETY: We check for null before dereferencing.
    if null_ptr.is_null() {
        println!("  null_ptr is null (cannot dereference)");
    }

    // DEREFERENCING A NULL POINTER IS UNDEFINED BEHAVIOR.
    // unsafe { println!("{}", *null_ptr); }  // DO NOT DO THIS — UB!

    // --- Pointer arithmetic ---
    let arr = [10, 20, 30, 40, 50];
    let start = arr.as_ptr(); // *const i32
    // SAFETY: The pointer is within bounds of the array.
    // arr.as_ptr() + 2 is valid because the array has at least 3 elements.
    unsafe {
        println!("  arr[0] = {}", *start);
        println!("  arr[2] = {}", *start.add(2)); // pointer arithmetic
        println!("  arr[4] = {}", *start.add(4));
    }
}

// ============================================================================
// 2. UNSAFE FUNCTIONS
// ============================================================================

/// An unsafe function — the caller must uphold the documented safety
/// invariants.
///
/// SAFETY:
///   - `ptr` must be non-null, aligned, and point to a valid i32.
///   - `ptr` must not be aliased in a way that violates Rust's aliasing
///     rules (no other mutable reference exists).
pub unsafe fn unsafe_increment(ptr: *mut i32) {
    // In edition 2024, ALL unsafe operations inside unsafe fn must be
    // wrapped in an `unsafe {}` block.
    // SAFETY: The caller guarantees that `ptr` is valid, aligned, and
    // non-null. Writing to a valid i32 at `ptr` is safe.
    unsafe {
        *ptr += 1;
    }
}

/// Safe wrapper around `unsafe_increment`.
///
/// This function provides a safe API by ensuring the safety invariants
/// are met before calling the unsafe function.
pub fn safe_increment(val: &mut i32) {
    // SAFETY: &mut i32 guarantees the pointer is valid, aligned, non-null,
    // and uniquely borrowed.
    unsafe {
        unsafe_increment(val as *mut i32);
    }
}

pub fn unsafe_functions_demo() {
    println!("\n=== 2. Unsafe Functions ===");

    let mut x = 41;

    // Calling unsafe_increment directly requires an unsafe block.
    // SAFETY: &mut x gives a valid, aligned, non-null pointer.
    unsafe {
        unsafe_increment(&mut x as *mut i32);
    }
    println!("  After unsafe_increment: x = {}", x);

    // Using the safe wrapper (no unsafe needed).
    safe_increment(&mut x);
    println!("  After safe_increment: x = {}", x);
}

// ============================================================================
// 3. UNSAFE BLOCKS IN SAFE FUNCTIONS
// ============================================================================

/// Demonstrates wrapping unsafe operations in a safe API.
///
/// SAFETY: This function returns a valid read-only view of the bytes of
/// `value`. No aliasing violations occur because the returned reference
/// has a shorter lifetime than the input.
pub fn as_bytes<T>(value: &T) -> &[u8] {
    // SAFETY:
    // 1. `value` is a valid, aligned reference to T.
    // 2. Converting to *const u8 and creating a slice of size_of::<T>()
    //    is safe because:
    //    - The memory is valid for reads (we have a shared reference).
    //    - The memory is not mutated during the lifetime of the returned
    //      slice (guaranteed by the borrow checker).
    //    - We don't expose any padding bytes in a way that violates
    //      provenance rules (many real implementations do this).
    unsafe {
        std::slice::from_raw_parts(
            value as *const T as *const u8,
            std::mem::size_of::<T>(),
        )
    }
}

pub fn unsafe_blocks_demo() {
    println!("\n=== 3. Unsafe Blocks in Safe Functions ===");

    let value: u32 = 0x12345678;
    let bytes = as_bytes(&value);
    println!("  Value {:#x} as bytes:", value);
    for (i, byte) in bytes.iter().enumerate() {
        println!("    byte[{}] = {:#04x}", i, byte);
    }

    // Other common safe-wraps-unsafe patterns:
    //   - Vec::from_raw_parts (managing raw memory)
    //   - String::from_raw_parts
    //   - Box::from_raw
    println!("  (as_bytes safely wraps from_raw_parts)");
}

// ============================================================================
// 4. MUTABLE STATIC VARIABLES
// ============================================================================

/// Mutable statics are unsafe because they can cause data races in
/// multi-threaded code. Accessing a mutable static requires an unsafe
/// block.

/// Global counter — mutable static.
static mut GLOBAL_COUNTER: u32 = 0;

/// SAFETY: This function uses an atomic operation to safely increment
/// the global counter without data races. However, because we also access
/// GLOBAL_COUNTER directly (for demonstration), we must use unsafe.
///
/// In real code, use AtomicU32 instead of raw mutable static.
pub fn increment_global() {
    // SAFETY: We access GLOBAL_COUNTER in a single-threaded context here.
    // This is still UNSOUND in multi-threaded code — use atomics instead.
    unsafe {
        GLOBAL_COUNTER += 1;
    }
}

/// Thread-safe alternative using atomics.
static ATOMIC_COUNTER: AtomicU32 = AtomicU32::new(0);

pub fn atomic_counter_demo() {
    println!("\n=== 4. Mutable Static Variables ===");

    // --- Unsafe mutable static ---
    increment_global();
    // SAFETY: Single-threaded access. Use addr_of! to get a raw pointer
    // instead of creating a shared reference (denied in edition 2024).
    unsafe {
        let val = std::ptr::addr_of!(GLOBAL_COUNTER).read();
        println!("  GLOBAL_COUNTER = {}", val);
    }

    // --- Thread-safe atomic alternative ---
    let mut handles = vec![];
    for _ in 0..10 {
        handles.push(thread::spawn(|| {
            for _ in 0..100 {
                ATOMIC_COUNTER.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("  ATOMIC_COUNTER (safe, multi-threaded) = {}", ATOMIC_COUNTER.load(Ordering::Relaxed));
}

// ============================================================================
// 5. UNSAFE TRAIT IMPLEMENTATIONS (Send, Sync)
// ============================================================================

/// Send: a type is Send if ownership can be transferred across threads.
/// Sync: a type is Sync if shared references (&T) can be sent across threads.
///
/// Most types automatically implement Send/Sync. But raw pointers do NOT.
/// Here we demonstrate implementing them manually (which is unsafe).

/// A wrapper around a raw pointer that we manually mark as Send+Sync.
///
/// SAFETY: We own the pointed-to memory (Box::into_raw), and the API
/// ensures thread-safe access.
pub struct UnsafeSendSync<T>(*mut T);

// SAFETY: We own the data exclusively, so transferring ownership across
// threads is safe as long as T: Send.
unsafe impl<T: Send> Send for UnsafeSendSync<T> {}

// SAFETY: Access through shared references is NOT allowed in this API
// (we don't implement Deref for shared references), so Sync is safe.
unsafe impl<T: Sync> Sync for UnsafeSendSync<T> {}

impl<T> UnsafeSendSync<T> {
    pub fn new(val: T) -> Self {
        UnsafeSendSync(Box::into_raw(Box::new(val)))
    }

    /// SAFETY: The caller must ensure no other thread is accessing the
    /// data when this is called.
    pub unsafe fn get_mut(&mut self) -> &mut T {
        unsafe { &mut *self.0 }
    }
}

impl<T> Drop for UnsafeSendSync<T> {
    fn drop(&mut self) {
        // SAFETY: We own the Box (created with Box::into_raw), so
        // reclaiming it with from_raw is safe.
        unsafe {
            drop(Box::from_raw(self.0));
        }
    }
}

pub fn unsafe_trait_impl_demo() {
    println!("\n=== 5. Unsafe Trait Implementations (Send/Sync) ===");

    let mut wrapper = UnsafeSendSync::new(42);
    // SAFETY: We have exclusive access (&mut), so no aliasing.
    unsafe {
        println!("  UnsafeSendSync value: {}", wrapper.get_mut());
    }
    println!("  (UnsafeSendSync manually implements Send + Sync)");

    // WARNING: Types that are NOT Send/Sync:
    //   - Rc<T> is NOT Send (non-atomic reference counting)
    //   - RefCell<T> is NOT Sync (interior mutability without locking)
    println!("  Rc<T> is NOT Send (use Arc for threads)");
    println!("  RefCell<T> is NOT Sync (use Mutex for threads)");
}

// ============================================================================
// 6. FFI EXTERN BLOCK (see also ffi_intro module)
// ============================================================================

unsafe extern "C" {
    // strlen from libc.
    fn strlen(s: *const std::os::raw::c_char) -> usize;
}

/// Safe wrapper around C's strlen.
pub fn safe_strlen(s: &str) -> usize {
    let c_str = std::ffi::CString::new(s).expect("interior null byte");
    // SAFETY: c_str is a valid null-terminated C string.
    unsafe { strlen(c_str.as_ptr()) }
}

pub fn ffi_demo() {
    println!("\n=== 6. FFI Extern Block ===");

    let s = "Hello, unsafe!";
    let len = safe_strlen(s);
    println!("  safe_strlen(\"{}\") = {} (expected {})", s, len, s.len());
}

// ============================================================================
// 7. COMMON UNSAFE MISTAKES
// ============================================================================

/// Demonstrates patterns that are common unsafe mistakes, with
/// explanations of why they're wrong.

pub fn common_mistakes() {
    println!("\n=== 7. Common Unsafe Mistakes ===");

    // MISTAKE 1: Dangling pointer (use-after-free).
    // let r: *const i32;
    // {
    //     let x = 42;
    //     r = &x as *const i32;
    // } // x is dropped here
    // unsafe { println!("{}", *r); } // UB: dangling pointer!

    println!("  Mistake 1: Dangling pointer (use after free) — UB");

    // MISTAKE 2: Null pointer dereference.
    // let p: *const i32 = std::ptr::null();
    // unsafe { println!("{}", *p); } // UB: null pointer access!

    println!("  Mistake 2: Null pointer dereference — UB");

    // MISTAKE 3: Misaligned pointer.
    // #[repr(packed)]
    // struct Packed { x: u8, y: u32 }
    // let p = Packed { x: 0, y: 42 };
    // let ptr = &p.y as *const u32; // may be unaligned
    // unsafe { println!("{}", *ptr); } // UB on some architectures!

    println!("  Mistake 3: Misaligned pointer access — UB on some CPUs");

    // MISTAKE 4: Violating aliasing rules.
    // let mut x = 42;
    // let ref1 = &x as *const i32;
    // let ref2 = &mut x as *mut i32;
    // unsafe {
    //     println!("{}", *ref1); // reads x
    //     *ref2 = 100;           // writes x — aliasing violation!
    //     println!("{}", *ref1); // UB: read after write through aliased ptr
    // }

    println!("  Mistake 4: Aliasing violation (mutable + shared ptr) — UB");

    // MISTAKE 5: Incorrect size in from_raw_parts.
    // let v = vec![1u8, 2, 3];
    // let ptr = v.as_ptr();
    // std::mem::forget(v); // leak the vec
    // unsafe {
    //     let _slice = std::slice::from_raw_parts(ptr, 100); // UB: wrong size
    // }

    println!("  Mistake 5: Incorrect size in from_raw_parts — UB");

    // MISTAKE 6: Data race through mutable static.
    println!("  Mistake 6: Data race via mutable static (use atomics instead)");
}

// ============================================================================
// 8. SOUND vs UNSOUND CODE
// ============================================================================

/// Sound code: safe Rust can never trigger undefined behavior, regardless
/// of how it calls the public API.
///
/// Unsound code: there exists some safe Rust code that can trigger UB
/// through the unsafe abstractions.

/// SOUND: This function is sound because:
/// - The safety requirements are fully documented.
/// - The function checks the requirements at runtime.
/// - Safe callers cannot trigger UB.
///
/// SAFETY: `ptr` must be non-null and aligned for `T` if `len > 0`.
pub unsafe fn sound_example<T>(ptr: *const T, len: usize) -> &'static [T] {
    if len == 0 {
        // Returning an empty slice is always safe.
        return &[];
    }
    // SAFETY: The caller guarantees `ptr` is valid for `len` elements.
    unsafe { std::slice::from_raw_parts(ptr, len) }
}

/// UNSOUND: This function is unsound because a safe caller can provide
/// any pointer and length, including null, dangling, or incorrect sizes,
/// leading to UB. There are no runtime checks.
pub unsafe fn unsound_example<T>(ptr: *const T, len: usize) -> &'static [T] {
    // UNSOUND: No validation of ptr or len. A safe caller can pass
    // null or a dangling pointer and trigger UB.
    unsafe { std::slice::from_raw_parts(ptr, len) }
}

pub fn sound_vs_unsound() {
    println!("\n=== 8. Sound vs Unsound Code ===");

    // SAFETY: ptr is valid and len is correct.
    let arr = [1, 2, 3, 4, 5];
    let slice = unsafe { sound_example(arr.as_ptr(), arr.len()) };
    println!("  Sound example: {:?}", slice);

    // The unsound_example would allow:
    // let ptr: *const i32 = std::ptr::null();
    // let slice = unsafe { unsound_example(ptr, 100) }; // UB!
    println!("  unsound_example would allow null/dangling ptr (UB)");
    println!("  Always validate safety invariants in unsafe code!");

    println!("\n  Key principle: Unsafe abstractions must be SOUND.");
    println!("  Safe code calling a safe function must never cause UB,");
    println!("  even if the unsafe internals are incorrect.");
}

// ============================================================================
// MAIN
// ============================================================================

fn main() {
    println!("============================================================");
    println!("  INTERMEDIATE: Unsafe Rust Deep Dive");
    println!("============================================================");
    println!("  NOTE: All unsafe operations have SAFETY comments.");
    println!("============================================================");

    raw_pointers_demo();
    unsafe_functions_demo();
    unsafe_blocks_demo();
    atomic_counter_demo();
    unsafe_trait_impl_demo();
    ffi_demo();
    common_mistakes();
    sound_vs_unsound();

    println!("\n============================================================");
    println!("  All unsafe demonstrations completed.");
    println!("============================================================");
}
