# Rust FFI (Foreign Function Interface)

**File:** `src/main.rs`

## What Is FFI?

FFI (Foreign Function Interface) allows Rust code to call functions written in other languages (typically C) and vice-versa. This is essential for interoperating with system libraries, legacy code, or performance-critical C libraries.

```rust
extern "C" {
    fn strlen(s: *const u8) -> usize;
}
```

---

## `extern` Blocks

An `extern` block declares functions implemented in another language. These are **unsafe to call** because the compiler cannot verify their safety contracts.

```rust
extern "C" {
    fn abs(x: i32) -> i32;
    fn sqrt(x: f64) -> f64;
}

fn main() {
    unsafe {
        println!("abs(-5) = {}", abs(-5));
    }
}
```

### Calling Conventions

The string after `extern` specifies the ABI (Application Binary Interface):

| ABI | Use Case |
|---|---|
| `"C"` | Standard C ABI — most common for FFI |
| `"system"` | Platform's default C ABI |
| `"stdcall"` | Windows API (Win32) |
| `"fastcall"` | MSVC fastcall convention |
| `"rust"` | Rust's own ABI (no stability guarantee) |
| `"C-unwind"` | C ABI that permits unwinding through frames |

Using the wrong ABI causes **undefined behavior**.

---

## `#[link]` Attribute

The `#[link]` attribute tells the linker which native library to link against:

```rust
#[link(name = "m")] // link libm (math library)
extern "C" {
    fn sqrt(x: f64) -> f64;
}
```

```rust
#[link(name = "pthread")]
extern "C" {
    fn pthread_create(...) -> i32;
}
```

On Windows, you can specify the kind of library:

```rust
#[link(name = "user32", kind = "dylib")]
extern "C" {
    fn MessageBoxA(...) -> i32;
}
```

---

## `#[no_mangle]` and `#[export_name]`

When **exporting** Rust functions for external consumption, symbols must follow C naming conventions. Rust's name mangling would otherwise produce unlinkable symbols:

```rust
#[no_mangle]
pub extern "C" fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

`#[no_mangle]` instructs the compiler to emit the symbol with its original name. Without it, the linker (and other languages) cannot find the function.

For controlling the exported symbol name precisely:

```rust
#[export_name = "my_custom_add"]
pub extern "C" fn add_rs(a: i32, b: i32) -> i32 {
    a + b
}
```

---

## `repr(C)` — Memory Layout

Rust structs have **no guaranteed layout** — the compiler may reorder fields or add padding. For FFI, you must match C's layout rules:

```rust
#[repr(C)]
struct Point {
    x: f64,
    y: f64,
}
```

Other `repr` options for FFI:

| Attribute | Layout Rule |
|---|---|
| `#[repr(C)]` | Follows C layout rules (field order preserved) |
| `#[repr(transparent)]` | Same layout as single non-ZST field |
| `#[repr(i32)]` | Specify discriminant type for enums |
| `#[repr(C, u8)]` | C layout with explicit discriminant type |

---

## Safety Requirements

Calling foreign functions is **inherently unsafe** because:

1. **No lifetime guarantees** — a raw pointer may dangle.
2. **No type safety** — the C side might reinterpret bytes arbitrarily.
3. **No memory safety** — the C code could write past a buffer.
4. **No unwind safety** — C functions must not unwind into Rust (use `"C-unwind"` if needed).
5. **Null pointers** — C functions often accept or return null.

### Best Practice: Safe Wrappers

Always wrap unsafe FFI calls in safe abstractions:

```rust
mod ffi {
    extern "C" {
        fn strlen(s: *const u8) -> usize;
    }
}

pub fn safe_strlen(s: &str) -> usize {
    unsafe { ffi::strlen(s.as_ptr()) }
}
```

---

## Build Scripts (`build.rs`)

For complex FFI setups involving C source code compilation, use a `build.rs` script:

```rust
// build.rs
fn main() {
    cc::Build::new()
        .file("src/c_helpers.c")
        .compile("c_helpers");
}
```

The `cc` crate provides cross-platform C compilation. Add it to `build-dependencies` in `Cargo.toml`:

```toml
[build-dependencies]
cc = "1.0"
```

---

## Bindgen Overview

Manually writing FFI bindings for large C headers is error-prone. [bindgen](https://rust-lang.github.io/rust-bindgen/) auto-generates Rust FFI bindings from C headers:

```rust
// Use bindgen in build.rs:
let bindings = bindgen::Builder::default()
    .header("wrapper.h")
    .generate()
    .expect("Unable to generate bindings");
bindings.write_to_file("src/bindings.rs").unwrap();
```

---

## Common Pitfalls

| Pitfall | Consequence |
|---|---|
| **Wrong ABI** | Stack corruption, UB |
| **Missing `#[repr(C)]`** | Wrong field offsets, UB |
| **Not checking null pointers** | Dereferencing null, crash |
| **Assuming C code is thread-safe** | Data races, UB |
| **Returning Rust `String` across FFI** | Double-free, UB (use `CString`) |
| **Catching panics across FFI** | Undefined behavior (unless `"C-unwind"`) |
| **Not using `extern "C"` on function pointers** | Wrong call convention |

---

## Related Concepts

- **`unsafe`** — FFI calls always require `unsafe`.
- **Raw pointers `*const T` / `*mut T`** — the bridge between Rust references and C pointers.
- **`std::ffi::CString` / `CStr`** — safe wrappers for C strings.
- **`std::os::raw`** — platform-specific C type aliases (`c_int`, `c_char`, etc.).
- **Panic safety** — panicking across FFI boundaries is UB without `"C-unwind"`.

---

## Running

```bash
cargo run -p intermediate-ffi-intro
```
