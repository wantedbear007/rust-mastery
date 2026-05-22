# Rust Unsafe

**File:** `src/main.rs`

## What Is Unsafe Rust?

Unsafe Rust is not "code that might crash" or "code that bypasses the compiler." It is a **tool** for operations the compiler cannot prove are safe. The `unsafe` keyword enables five specific capabilities while still requiring the programmer to uphold Rust's safety invariants manually.

```rust
unsafe {
    // Five superpowers available here
}
```

### Safety vs Behavioral Invariants

| Kind | Who Checks | What It Prevents |
|---|---|---|
| **Memory safety** | Compiler (safe) / You (unsafe) | UB: segfaults, use-after-free, data races |
| **Behavioral correctness** | You (via tests) | Logic bugs, wrong output |

Unsafe Rust is about memory safety, not correctness. Even in an `unsafe` block, the reference and type system still apply — you just take on additional responsibility.

---

## The Five Unsafe Superpowers

### 1. Dereference a Raw Pointer

```rust
let mut x = 42;
let r1 = &x as *const i32;     // immutable raw pointer
let r2 = &mut x as *mut i32;   // mutable raw pointer

unsafe {
    println!("r1 points to {}", *r1);
    *r2 = 100;
    println!("x is now {}", x);
}
```

Raw pointers (`*const T`, `*mut T`) differ from references:
- May be **null** or **dangling**
- No automatic lifetime tracking
- No aliasing guarantees
- Can be created in safe code, but **dereferenced** only in `unsafe`

### 2. Call an Unsafe Function or Method

```rust
unsafe fn dangerous() {}

fn main() {
    unsafe {
        dangerous();
    }
}

// All FFI functions are unsafe:
extern "C" {
    fn strlen(s: *const u8) -> usize;
}
```

### 3. Access or Modify a Mutable Static Variable

```rust
static mut COUNTER: u32 = 0;

fn increment() {
    unsafe {
        COUNTER += 1; // reading or writing mutable statics is unsafe
    }
}
```

Use `std::sync::atomic::AtomicU32` instead in practical code.

### 4. Implement an Unsafe Trait

```rust
unsafe trait MyUnsafeTrait {}
unsafe impl MyUnsafeTrait for i32 {}
```

The compiler trusts you to uphold the trait's safety contract. Examples: `Send`, `Sync`.

```rust
// This is safe because the type contains no references
struct MyType(*const u8);
unsafe impl Send for MyType {}
unsafe impl Sync for MyType {}
```

### 5. Access Fields of a Union

```rust
union IntOrFloat {
    i: i32,
    f: f32,
}

fn main() {
    let u = IntOrFloat { f: 3.14 };
    unsafe {
        println!("bits of 3.14: {}", u.i);
    }
}
```

---

## When Unsafe Is Needed

| Scenario | Why It Needs `unsafe` |
|---|---|
| **FFI** | External code does not follow Rust's safety rules |
| **Raw memory manipulation** | Compiler cannot verify validity of raw pointers |
| **Inline assembly** | Architecture-specific instructions |
| **Performance-critical abstractions** | Bypassing bounds checks for speed |
| **Custom allocators** | Managing memory manually |
| **Unsafe trait impls** | Asserting thread-safety (`Send`, `Sync`) |
| **Pin guarantees** | Pinning requires manual invariant verification |

### When Unsafe Is NOT Needed

- **Performance** alone is rarely a good reason. Profile first.
- **Avoiding the borrow checker** usually indicates a design problem.
- **Because you're learning** — safe Rust is already very expressive.

---

## Common Mistakes

### 1. Creating Dangling Pointers

```rust
fn dangling() -> *const i32 {
    let x = 42;
    &x as *const i32 // x is dropped after function returns!
}
```

Fix: ensure the data outlives the pointer, or use `Box::into_raw`.

### 2. Incorrect `repr(C)` for FFI

```rust
#[repr(C)] // FORGETTING THIS changes layout!
struct WrongLayout {
    a: u8,
    b: u64, // alignment padding added by C but maybe not Rust default
}
```

### 3. Aliasing Violations

The compiler assumes references follow strict aliasing. Violating this is UB:

```rust
let mut x = 42;
let r = &mut x;
unsafe {
    let alias = &mut *r as *mut i32;
    *alias = 99; // UB! r still active as mutable reference
}
```

### 4. Panic Across FFI Boundary

```rust
extern "C" fn callback() {
    panic!("unwinding into C code"); // UB unless "C-unwind"
}
```

### 5. Wrong Sized Type in `std::mem::transmute`

```rust
let n = 42u32;
let f: f32 = unsafe { std::mem::transmute(n) }; // OK: same size

let b = [0u8; 4];
let n: u32 = unsafe { std::mem::transmute(b) }; // OK

// WRONG: transmute is silent about size mismatches at compile time!
// let bad: [u8; 3] = unsafe { std::mem::transmute(42u32) }; // compile error
```

---

## Guidelines for Safe Unsafe Code

### 1. Minimize Unsafe Blocks

Keep `unsafe` blocks as small as possible:

```rust
// BAD — large unsafe block
unsafe {
    let p = layout.alloc();
    if p.is_null() { return None; }
    let slice = slice::from_raw_parts_mut(p.as_ptr(), layout.size());
    // ... complex logic ...
}

// GOOD — small, focused unsafe block
let ptr = unsafe { alloc::alloc(layout) };
if ptr.is_null() {
    return None;
}
let slice = unsafe { slice::from_raw_parts_mut(ptr, layout.size()) };
```

### 2. Use Safe Abstractions

```rust
mod my_unsafe {
    use std::ptr;

    pub fn increment_and_get(ptr: *mut i32) -> i32 {
        unsafe { *ptr += 1; *ptr }
    }
}
```

### 3. Document Safety Invariants

Every unsafe function should document what the caller must guarantee:

```rust
/// # Safety
///
/// - `ptr` must be valid, aligned, and non-null.
/// - `ptr` must not be aliased by any other mutable reference.
/// - The caller must ensure no other thread writes to `ptr` concurrently.
unsafe fn write_value(ptr: *mut i32, val: i32) {
    *ptr = val;
}
```

### 4. Prefer Safe Alternatives

| Unsafe | Safe Alternative |
|---|---|
| `*ptr = val` | `&mut *ptr` (when valid) |
| `transmute` | `From`/`Into`, `bytemuck`, type-safe conversions |
| `union` | Enum with well-defined variants |
| Mutable static | `AtomicU32`, `OnceLock`, `Mutex` |
| Raw allocation | `Box`, `Vec`, `String` |

---

## Related Concepts

- **FFI** — `extern` blocks are always unsafe to call.
- **`no_mangle`** — disables name mangling for symbol export.
- **`repr(C)`** — guarantees C-compatible layout for FFI types.
- **`Pin`** — ensures data is never moved; requires manual invariant checking.
- **`Send` / `Sync`** — unsafe traits marking thread safety.
- **`NonNull<T>`** — a safe wrapper around `*mut T` guaranteeing non-null.
- **MIRI** — a tool to detect undefined behavior in unsafe code (`cargo +nightly miri`).

---

## Running

```bash
cargo run -p intermediate-unsafe-rust
```
