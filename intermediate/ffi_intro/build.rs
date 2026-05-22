// ============================================================================
// build.rs — FFI Introduction
// ============================================================================
//
// This build script is executed by Cargo BEFORE the crate is compiled.
// It tells the Rust compiler to link against the system C library.
//
// Key points:
// - `cargo:rustc-link-lib=c`  →  links libc (the C standard library)
// - On macOS, libc is part of the system; on Linux it's glibc or musl.
// - Without this, `extern "C"` functions like `strlen`, `puts` would
//   produce linker errors because the linker wouldn't know where to find
//   their implementations.
//
// Other common link directives:
//   cargo:rustc-link-lib=pthread   →  links libpthread
//   cargo:rustc-link-lib=m         →  links libm (math library)
//   cargo:rustc-link-search=/path  →  adds a library search path
//   cargo:rerun-if-changed=wrapper.h  →  rebuild if a header changes
//
// For more complex FFI, consider using `cc` or `cmake` crates to compile
// C source from within build.rs.
// ============================================================================

fn main() {
    // Instruct Cargo to link against the C standard library.
    // This is usually automatic, but made explicit here for educational
    // purposes.
    println!("cargo:rustc-link-lib=c");
}
