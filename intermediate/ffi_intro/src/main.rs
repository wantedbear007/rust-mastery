// ============================================================================
// INTERMEDIATE: FFI (Foreign Function Interface) Introduction
// ============================================================================
//
// Rust's FFI allows calling functions written in other languages (typically
// C). This module demonstrates:
//  - Declaring extern "C" blocks
//  - Calling C standard library functions (strlen, puts)
//  - Safety wrappers around unsafe FFI
//  - ABI considerations with repr(C)
//  - Build script linking (see build.rs)
// ============================================================================

use std::ffi::CString;
use std::os::raw::c_char;

// ============================================================================
// 1. EXTERN "C" BLOCKS
// ============================================================================
//
// `unsafe extern "C"` declares functions implemented in another language
// using the C ABI (Application Binary Interface).
//
// In edition 2024, extern blocks must be marked `unsafe` to indicate that
// the declarations inside may have safety invariants that Rust cannot verify.
//
// The "C" ABI specifies:
//   - Calling convention (who cleans the stack)
//   - How arguments are passed (registers vs stack)
//   - How structs are laid out in memory
//   - Name mangling (none — exactly the symbol name as written)

unsafe extern "C" {
    // C standard library: size_t strlen(const char *s);
    // Returns the length of a null-terminated byte string.
    fn strlen(s: *const c_char) -> usize;

    // C standard library: int puts(const char *s);
    // Writes a null-terminated string to stdout followed by a newline.
    // Returns non-negative on success, EOF on error.
    fn puts(s: *const c_char) -> i32;

    // C standard library: int abs(int j);
    // Returns the absolute value of an integer.
    fn abs(j: i32) -> i32;

    // C standard library: double sqrt(double x);
    // Computes the square root of x. Domain error if x < 0.
    fn sqrt(x: f64) -> f64;
}

// ============================================================================
// 2. SAFETY WRAPPERS
// ============================================================================
//
// Raw FFI calls are `unsafe` because:
//   - Pointers might be null or dangling
//   - Strings might not be null-terminated
//   - Functions might have side effects
//   - The callee might violate memory safety
//
// We wrap each call in a safe function that validates inputs and documents
// safety invariants.

/// Safe wrapper around C's `strlen`.
///
/// SAFETY: This function is safe because it takes a Rust `&str`, which is
/// guaranteed to be valid UTF-8 and does not contain interior null bytes
/// (Rust strings can contain null bytes, but CString enforces no interior
/// nulls). The CString conversion ensures the string is null-terminated.
///
/// # Panics
/// Panics if `s` contains an interior null byte (this is caught by
/// `CString::new`).
pub fn safe_strlen(s: &str) -> usize {
    // `CString::new` ensures the string is null-terminated and has no
    // interior null bytes — a requirement for C string functions.
    let c_str = CString::new(s).expect("CString::new failed: interior null byte");

    // SAFETY:
    // 1. `c_str.as_ptr()` is a valid, non-null pointer to a null-terminated
    //    C string.
    // 2. `strlen` only reads bytes — it has no side effects.
    // 3. The memory is valid for the duration of the call.
    unsafe { strlen(c_str.as_ptr()) }
}

/// Safe wrapper around C's `puts`.
///
/// This takes a Rust `&str`, converts it to a C string, and prints it.
///
/// # Panics
/// Panics if `s` contains an interior null byte.
pub fn safe_puts(s: &str) {
    let c_str = CString::new(s).expect("CString::new failed: interior null byte");
    // SAFETY:
    // 1. `c_str.as_ptr()` is a valid, non-null, null-terminated C string.
    // 2. `puts` does not retain the pointer after returning.
    // 3. The return value indicates success (non-negative) or error (EOF).
    //    We ignore it here for simplicity.
    unsafe {
        puts(c_str.as_ptr());
    }
}

/// Safe wrapper around C's `abs`.
///
/// SAFETY: This is safe because `abs` operates on plain integers with no
/// pointer arguments, no side effects, and no undefined behavior for any
/// valid i32 input.
pub fn safe_abs(x: i32) -> i32 {
    // SAFETY: `abs` is a pure function with no memory safety requirements.
    unsafe { abs(x) }
}

/// Safe wrapper around C's `sqrt`.
///
/// SAFETY: This is safe because we check for domain errors before calling.
pub fn safe_sqrt(x: f64) -> Option<f64> {
    if x < 0.0 {
        return None; // domain error
    }
    // SAFETY: We've verified x >= 0, so no domain error occurs.
    unsafe { Some(sqrt(x)) }
}

// ============================================================================
// 3. repr(C) — C-compatible Struct Layout
// ============================================================================
//
// Rust structs have unspecified layout by default (the compiler may reorder
// fields for optimization). To interoperate with C, use `#[repr(C)]` which
// guarantees C-like layout: fields in declaration order with C alignment
// rules.

/// A C-compatible 2D point. This layout matches:
/// ```c
/// struct Point { double x; double y; };
/// ```
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

// Other repr options:
//   #[repr(C, packed)]   — no padding between fields (may be unaligned)
//   #[repr(align(N))]    — align the struct to N bytes
//   #[repr(u8)]          — for enums: force discriminant to be u8
//   #[repr(C, u8)]       — C-compatible tagged union representation

/// A C-compatible enum (tagged union).
#[repr(C, u8)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
}

// ============================================================================
// 4. ABI Considerations
// ============================================================================
//
// ABI (Application Binary Interface) details:
//   - Return types: small types in registers, large types via hidden pointer
//   - Argument passing: depends on platform (System V AMD64, AAPCS, etc.)
//   - Struct layout: `#[repr(C)]` ensures C-compatible padding and alignment
//   - Type sizes: use `std::os::raw::*` types (c_int, c_char, c_void, etc.)
//
// Common raw type mappings:
//   Rust             C                 Typical size
//   ────────────────────────────────────────────────
//   i32              int               4 bytes
//   i64              long long         8 bytes
//   f64              double            8 bytes
//   *mut c_char      char*             8 bytes (64-bit)
//   *mut c_void      void*             8 bytes (64-bit)

// ============================================================================
// 5. CALLING CONVENTIONS
// ============================================================================
//
// Rust supports several FFI calling conventions:
//   extern "C"       — default C ABI (platform-specific)
//   extern "system"  — like "C" but may differ (e.g., Win64)
//   extern "stdcall" — Windows stdcall (callee cleans stack)
//   extern "rust"    — default Rust ABI (unstable, not for FFI)
//   extern "thiscall" — Windows thiscall (C++ member functions)

/// Simulates calling a C function manually (for demonstration).
fn simulate_extern_call() {
    // SAFETY: We're demonstrating extern "C" declaration syntax.
    // This is not actually called because we don't link against it.
    unsafe extern "C" {
        // Hypothetical C function: double compute_value(double x, int n);
        fn compute_value(x: f64, n: i32) -> f64;
    }

    // The function pointer type for extern "C":
    type ExternFn = unsafe extern "C" fn(f64, i32) -> f64;

    // We could obtain this pointer via dlsym / GetProcAddress.
    let _ptr: Option<ExternFn> = None;
    // SAFETY: (not actually calling — just showing the pointer type)
    let _ = _ptr;
}

// ============================================================================
// MAIN
// ============================================================================

fn main() {
    println!("============================================================");
    println!("  INTERMEDIATE: FFI (Foreign Function Interface)");
    println!("============================================================");

    // --- Safe wrappers around C functions ---

    println!("\n--- Safe strlen wrapper ---");
    let s = "Hello, FFI!";
    let len = safe_strlen(s);
    println!("  strlen(\"{}\") = {} (Rust says len = {})", s, len, s.len());
    assert_eq!(len, s.len());

    println!("\n--- Safe puts wrapper ---");
    safe_puts("  Hello from C's puts() via Rust!");
    safe_puts("  This is printed by libc.");

    println!("\n--- Safe abs wrapper ---");
    let vals = [-5, 0, 42, -100];
    for &v in &vals {
        println!("  abs({}) = {}", v, safe_abs(v));
    }

    println!("\n--- Safe sqrt wrapper ---");
    for &v in &[9.0, 2.0, 0.0, -1.0] {
        match safe_sqrt(v) {
            Some(r) => println!("  sqrt({}) = {:.4}", v, r),
            None => println!("  sqrt({}) = domain error (negative input)", v),
        }
    }

    // --- repr(C) demonstration ---

    println!("\n--- repr(C) struct layout ---");
    let pt = Point { x: 3.0, y: 4.0 };
    println!("  Point: {:?}", pt);
    println!("  sizeof(Point) = {} bytes", std::mem::size_of::<Point>());
    // With repr(C), the layout is predictable:
    //   Offset 0: x (f64, 8 bytes)
    //   Offset 8: y (f64, 8 bytes)
    //   Total: 16 bytes

    println!("\n--- Calling convention summary ---");
    println!("  extern \"C\"      — Default C ABI (platform-specific)");
    println!("  extern \"system\"  — Like C, but Windows stdcall on x86");
    println!("  extern \"rust\"    — Default Rust ABI (not stable for FFI)");

    println!("\n============================================================");
    println!("  To verify linking: run `cargo run -p intermediate-ffi-intro`");
    println!("============================================================");
}
