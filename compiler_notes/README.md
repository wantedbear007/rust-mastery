# Understanding the Rust Compiler

> *"The compiler is not your enemy. It's the world's most pedantic code reviewer — and it's always on your side."*

Rust's compiler (`rustc`) is famous for two things: catching bugs that would be runtime crashes in other languages, and producing error messages that tell you exactly what's wrong and how to fix it. This guide teaches you to read, understand, and leverage the compiler.

---

## Table of Contents

- [How to Read Compiler Errors](#how-to-read-compiler-errors)
- [Common Error Patterns](#common-error-patterns)
- [Error Codes Reference](#error-codes-reference)
- [Using rustc --explain](#using-rustc---explain)
- [Architecture Overview](#architecture-overview)
- [Compiler IRs: HIR, MIR, LLVM IR](#compiler-irs-hir-mir-llvm-ir)
- [Compiler Flags for Debugging](#compiler-flags-for-debugging)

---

## How to Read Compiler Errors

Rust errors follow a structured format. Learning to parse them quickly is a superpower.

### Anatomy of an Error

```
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> src/main.rs:5:14
   |
4  |     let r1 = &s;
   |              -- immutable borrow occurs here
5  |     let r2 = &mut s;
   |              ^^^^^^ mutable borrow occurs here
6  |     println!("{}", r1);
   |                    -- immutable borrow later used here
```

**Breakdown:**
1. **Error code** (`E0502`) — a unique identifier for the error type
2. **Error message** — what went wrong
3. **Location** (`src/main.rs:5:14`) — file, line, column
4. **Diagnostic span** (`^`) — points to the relevant code
5. **Notes** — additional context, often with secondary spans

### Error Severity Levels

| Level | Meaning | Example |
|-------|---------|---------|
| `error` | Compilation cannot proceed | Type mismatch, borrow violation |
| `warning` | Code compiles but may be wrong | Unused variables, dead code |
| `note` | Additional context | Where a trait was implemented |
| `help` | Suggested fix | "Consider using `clone()` here" |

### Reading Multi-Span Errors

When an error involves multiple locations, the compiler shows all relevant spans:

```
error[E0499]: cannot borrow `v` as mutable more than once at a time
 --> src/main.rs:7:22
  |
5 |     let a = &mut v;
  |             ------ first mutable borrow occurs here
6 |     let b = &mut v;
7 |     let c = &mut v;
  |             ^^^^^^ second mutable borrow occurs here
8 |     println!("{}", a);
  |                    - first borrow later used here
```

The `|` characters with colors show the timeline of borrows. Read them top-to-bottom to understand the sequence.

---

## Common Error Patterns

### 1. Borrow Checker Errors

#### E0499: Cannot borrow as mutable more than once
```rust
let mut v = vec![1, 2, 3];
let a = &mut v;
let b = &mut v; // ERROR: E0499
println!("{a:?}");
```
**Fix:** Reduce the scope of borrows or restructure to avoid overlapping mutable references.

#### E0502: Cannot borrow as mutable because immutable
```rust
let mut s = String::from("hello");
let r1 = &s;
let r2 = &mut s; // ERROR: E0502
println!("{r1}");
```
**Fix:** Use the immutable borrow before creating the mutable one (NLL helps here).

#### E0597: Borrowed value does not live long enough
```rust
fn main() {
    let r;
    {
        let x = 5;
        r = &x; // ERROR: E0597
    }
    println!("{r}");
}
```
**Fix:** Ensure the borrowed data lives at least as long as the reference.

### 2. Lifetime Errors

#### E0106: Missing lifetime specifier
```rust
fn get_first(s1: &str, s2: &str) -> &str { // ERROR: E0106
    if s1.len() > s2.len() { s1 } else { s2 }
}
```
**Fix:** Add lifetime parameters: `fn get_first<'a>(s1: &'a str, s2: &'a str) -> &'a str`

#### E0312: Lifetime of reference does not match
```rust
fn foo<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    y // ERROR: E0312 — 'b may not outlive 'a
}
```
**Fix:** Ensure returned reference's lifetime is tied to the correct input.

### 3. Type Errors

#### E0308: Mismatched types
```rust
let x: i32 = "hello"; // ERROR: E0308
```
**Fix:** Use the correct type or convert explicitly.

#### E0277: Trait not implemented
```rust
fn print(x: impl std::fmt::Display) { println!("{x}"); }
print(vec![1, 2, 3]); // ERROR: E0277 — Vec doesn't implement Display
```
**Fix:** Implement the trait or use a different type/format.

#### E0599: No method named X found
```rust
let s = String::from("hello");
s.push(42); // ERROR: E0599 — push takes &str
```
**Fix:** Check the method signature or use the correct method.

### 4. Ownership Errors

#### E0382: Use of moved value
```rust
let s = String::from("hello");
let t = s;
println!("{s}"); // ERROR: E0382
```
**Fix:** Clone, borrow, or restructure to avoid the move.

#### E0505: Cannot move out of borrow
```rust
let mut v = vec![1, 2, 3];
let r = &v;
let x = *r; // ERROR: E0505 (for non-Copy types)
```
**Fix:** Clone the value or use a reference.

### 5. Async Errors

#### E0752: `async` function used in trait
```rust
trait Handler {
    async fn handle(&self); // ERROR (without unstable features)
}
```
**Fix:** Use a trait from the `async-trait` crate or return `Pin<Box<dyn Future>>`.

### 6. Unsafe Errors

#### E0133: Use of unsafe function requires unsafe block
```rust
std::slice::from_raw_parts(ptr, len); // ERROR: E0133
```
**Fix:** Wrap in `unsafe { }`.

---

## Error Codes Reference

### E0xxx: Compilation Errors

| Code | Description |
|------|-------------|
| E0004 | Non-exhaustive match |
| E0015 | Calls in constants limited to constant functions |
| E0023 | Pattern binding differs from expected type |
| E0038 | Trait object cannot be used without `dyn` or unsized |
| E0040 | Use of deprecated attribute |
| E0046 | Missing items in trait implementation |
| E0050 | Incorrect `impl` syntax |
| E0053 | Method parameter type mismatch in trait impl |
| E0057 | Number of parameters in impl differs from trait |
| E0060 | Wrong number of type arguments |
| E0061 | Wrong number of function arguments |
| E0067 | Invalid left-hand side of assignment |
| E0069 | `return` in function that returns nothing |
| E0070 | Invalid left-hand side of assignment operator |
| E0080 | Constant evaluation error |
| E0084 | Invalid `repr` attribute |
| E0090 | Invalid start of type arguments |
| E0092 | Undefined atomic operation |
| E0106 | Missing lifetime specifier |
| E0107 | Wrong number of lifetime parameters |
| E0109 | Type parameters on type alias |
| E0116 | Cannot define inherent impl for type outside crate |
| E0117 | Orphan rule: foreign trait impl on foreign type |
| E0118 | `impl` without a type |
| E0119 | Conflicting trait implementations |
| E0120 | Trait with no implementations |
| E0121 | Type parameter placed in wrong position |
| E0128 | Parenthesized type parameters not allowed |
| E0132 | Type with `repr` used in FFI |
| E0133 | Unsafe code requires unsafe block |
| E0152 | Duplicate lang item |
| E0154 | Non-ASCII identifier |
| E0158 | Invalid `repr` — conflicts with other `repr`s |
| E0161 | Cannot move from a value behind a reference |
| E0170 | Pattern type mismatch |
| E0178 | `&` and `dyn` syntax ordering |
| E0184 | Derived traits conflict with explicit impl |
| E0185 | Unsafe impl for safe trait |
| E0186 | Method not found in trait |
| E0197 | Inherent impl for type outside crate |
| E0198 | Negative impl with no trait to negate |
| E0199 | Implementing trait while also deriving it |
| E0200 | Unnecessary `unsafe` |
| E0201 | Duplicate associated item |
| E0204 | Deriving `Copy` on a type with `Drop` |
| E0206 | Can't `Copy` a type with `Drop` |
| E0210 | Type parameter must be used as type parameter |
| E0214 | Parenthesized generics without `Fn` |
| E0220 | Associated type not found |
| E0221 | Ambiguous associated type |
| E0222 | Constraint in inherent impl |
| E0223 | Ambiguous associated type in `Fn` |
| E0225 | Multiple `dyn` traits with auto traits |
| E0229 | Associated type binding not allowed |
| E0230 | `#[derive]` on a trait |
| E0231 | Only one derive is allowed per attribute |
| E0232 | Missing `?` in custom `derive` |
| E0243 | Wrong number of type arguments for trait |
| E0244 | Wrong number of type arguments for method |
| E0252 | Two imports with same name |
| E0254 | Wrong import name |
| E0255 | Import conflicts with outer scope |
| E0256 | Import conflicts with another import |
| E0259 | Crate name not found |
| E0260 | Expected name, found keyword |
| E0261 | Use of undeclared lifetime |
| E0262 | Invalid lifetime parameter name |
| E0263 | Lifetime parameter with same name |
| E0264 | Unknown external lang item |
| E0265 | `extern` block with no items |
| E0267 | `loop` body with no condition |
| E0268 | `loop` with no body |
| E0269 | Not all control paths return a value |
| E0271 | Type mismatch resolving bounds |
| E0275 | Overflow evaluating trait bound |
| E0276 | `impl` has stricter requirements than trait |
| E0277 | Trait not implemented |
| E0281 | Type mismatch in function argument |
| E0282 | Type annotation needed |
| E0283 | Type annotation needed (multiple impls) |
| E0284 | Type cannot be inferred |
| E0286 | Inherent impl overlaps with trait impl |
| E0297 | Associated items in trait with non-const |
| E0308 | Mismatched types |
| E0309 | Type parameter not constrained by impl |
| E0310 | Type parameter not constrained by type |
| E0312 | Lifetime mismatch |
| E0317 | `if` expression without `else` returns `()` |
| E0321 | Cross-crate associated type with defaults |
| E0322 | `Sized` bound not satisfied |
| E0328 | Unsupported lang item |
| E0329 | Associated type with type parameter |
| E0365 | Private type in public interface |
| E0366 | Private type in public interface (enum) |
| E0367 | Private type in public interface (struct) |
| E0368 | Private type in public interface (union) |
| E0369 | Binary operation on mismatched types |
| E0373 | Closure may outlive the current function |
| E0382 | Use of moved value |
| E0384 | Cannot reassign to immutable variable |
| E0387 | Invalid reference |
| E0388 | Cannot use `self` as a type |
| E0390 | Private method used in public context |
| E0391 | Type parameter not used |
| E0392 | Lifetime parameter not used |
| E0393 | Method's type parameters outnumber trait's |
| E0394 | `#[inline]` on a function without body |
| E0395 | Private associated item not used |
| E0396 | Private method, used outside |
| E0397 | Public type mentions private type |
| E0398 | Private type in public interface |
| E0401 | Inner items can't capture outer generics |
| E0403 | Same type parameter used multiple times |
| E0404 | No `impl` for this trait |
| E0405 | Trait is private |
| E0407 | Method is not a member of trait |
| E0408 | Variable `_` is not bound in pattern |
| E0409 | Variable `_` is bound in pattern |
| E0411 | Use of `Self` outside of impl |
| E0412 | Type name not found |
| E0415 | Identifier bound more than once |
| E0416 | Identifier bound more than once |
| E0422 | Missing field in struct initializer |
| E0423 | Expected value, found struct variant |
| E0424 | Expected value, found module |
| E0425 | Name not found |
| E0426 | Use of undeclared label |
| E0428 | Use of `Self` outside of type definition |
| E0429 | `self` import only allowed in `use` |
| E0430 | `self` import can only appear once |
| E0431 | `self` import can only appear in a list of imports |
| E0432 | Invalid import path |
| E0433 | Failed to resolve module |
| E0434 | `self` in use path |
| E0435 | Non-constant value in constant |
| E0436 | Functional record update syntax on tuple struct |
| E0437 | Associated type not allowed here |
| E0438 | Associated const not allowed here |
| E0439 | Invalid `repr` with unsized type |
| E0445 | Cannot call private trait method |
| E0446 | Cannot call private inherent method |
| E0447 | Private type in public interface |
| E0448 | Private enum in public interface |
| E0449 | Visibility doesn't match |
| E0451 | `pub` method on private type |
| E0452 | Invalid attribute |
| E0453 | `allow`/`warn`/`deny` attribute on unsupported item |
| E0454 | Unknown lint |
| E0455 | `link` attribute usage error |
| E0458 | Unknown link name |
| E0459 | `link` attribute requires path |
| E0463 | Can't find crate |
| E0466 | Macro import not found |
| E0468 | Non-imported macro |
| E0469 | Non-imported macro variable |
| E0470 | Duplicate macro export |
| E0471 | Unknown `link` kind |
| E0472 | `asm!` is unsupported |
| E0473 | `asm!` with `const` |
| E0474 | `asm!` with `sym` |
| E0475 | `asm!` with invalid options |
| E0476 | `asm!` with `volatile` |
| E0477 | `asm!` with `clobber_abi` |
| E0478 | `asm!` with too many operands |
| E0479 | `asm!` duplicate operand |
| E0480 | `asm!` operand not found |
| E0481 | `asm!` missing operand |
| E0482 | `asm!` constraint error |
| E0483 | `asm!` with `inout` and `inlateout` |
| E0484 | `asm!` with `lateout` and `inlateout` |
| E0485 | `asm!` with `options` |
| E0486 | `asm!` with `raw` |
| E0487 | `asm!` with `noreturn` |
| E0488 | `asm!` with `nomem` |
| E0489 | `asm!` with `readonly` |
| E0490 | `asm!` with `preserves_flags` |
| E0491 | `asm!` with `noreturn` and value |
| E0492 | `asm!` with `may_unwind` |
| E0493 | `Drop` impl conflicts with `Copy` |
| E0495 | Cannot infer lifetime |
| E0496 | Lifetime name shadows |
| E0497 | `unsafe` trait auto-implemented |
| E0498 | Malformed `match` pattern |
| E0499 | Cannot borrow as mutable more than once |
| E0500 | Closure requires unique access |
| E0501 | Cannot move out of captured variable |
| E0502 | Cannot borrow as mutable because also immutable |
| E0503 | Cannot use `&mut` because previously borrowed |
| E0504 | Cannot move out of borrowed content |
| E0505 | Cannot move out of borrow |
| E0506 | Cannot assign to `x` because borrowed |
| E0507 | Cannot move out of a shared reference |
| E0508 | Cannot move out of type `[T]` |
| E0509 | Cannot move out of type implementing `Drop` |
| E0510 | Cannot move out of type with drop |
| E0511 | Invalid `asm!` |
| E0512 | Type mismatch in transmute |
| E0514 | Type mismatch in cast |
| E0515 | Cannot return value referencing local variable |
| E0516 | `typeof` is not available |
| E0517 | `#[derive]` on a union |
| E0518 | `#[derive]` on a unit struct |
| E0519 | Multiple `impl` blocks with same items |
| E0520 | Non-empty tail pattern |
| E0522 | `extern` type with no size |
| E0524 | `unsafe` in const context |
| E0525 | Expected a closure that takes 0 arguments |
| E0527 | Expected a pattern, found a variable |
| E0528 | Expected exactly one pattern |
| E0529 | Expected tuple struct pattern |
| E0530 | Expected binding, found match guard |
| E0531 | Unsupported `field` in struct pattern |
| E0532 | Pattern arm not matched |
| E0533 | `if` and `else` have incompatible types |
| E0534 | `inline` was stabilized |
| E0535 | `#[used]` with static |
| E0536 | `#[no_mangle]` on local variable |
| E0537 | `#[used]` with function |
| E0538 | `#[no_mangle]` with generic function |
| E0539 | `extern` with incorrect ABI |
| E0540 | Multiple `repr` attributes |
| E0541 | `repr` on unsupported type |
| E0542 | `repr(C)` on enum without discriminant |
| E0543 | `repr` version |
| E0544 | Multiple `link` attributes |
| E0545 | `#[cfg]` on an expression without `cfg` |
| E0546 | `#[cfg]` not allowed on trait item |
| E0547 | `#[cfg]` not allowed on inherent impl item |
| E0549 | `#[deprecated]` on trait impl |
| E0550 | `#[deprecated]` with no reason |
| E0551 | Invalid deprecation version |
| E0552 | `#[deprecated]` attribute |
| E0554 | `#[feature]` is not allowed on stable |
| E0557 | Feature has been removed |
| E0558 | Feature specified is unknown |
| E0559 | Feature specified but not declared |
| E0560 | Struct field not found |
| E0561 | Pattern overlap |
| E0562 | `abstract` not supported |
| E0563 | Overriding method for `Deref` |
| E0564 | `#[inline]` on trait method with body |
| E0565 | `#[inline]` on FFI function |
| E0566 | Conflicting `#[inline]` |
| E0567 | Auto traits cannot be negative |
| E0568 | Auto trait with super traits |
| E0569 | Type parameter in `const` argument |
| E0570 | `const` argument is missing |
| E0571 | `break` with value outside of loop |
| E0572 | `return` with value in void function |
| E0573 | `?` operator used in function returning `()` |
| E0574 | `?` operator used in `main` |
| E0575 | `?` operator used in `#[no_mangle]` function |
| E0576 | `?` operator in const context |
| E0577 | Return type not `Result` or `Option` |
| E0578 | `?` operator in `try` block |
| E0579 | Type mismatch in `?` operator |
| E0580 | `main` has wrong type |
| E0581 | `start` lang item has wrong type |
| E0582 | `extern` block with `start` |
| E0583 | File not found for module |
| E0584 | File for module is not a valid file |
| E0585 | `unsafe` impl for `Send` |
| E0586 | `unsafe` impl for `Sync` |
| E0587 | Type has conflicting `Send` impls |
| E0588 | Type has conflicting `Sync` impls |
| E0589 | Invalid `#[thread_local]` |
| E0590 | `break` with value in `while`/`for` |
| E0591 | `for` loop pattern |
| E0592 | Method or associated function already defined |
| E0593 | `type` is not a method receiver |
| E0594 | Method `X` is not a member of trait `Y` |
| E0595 | Lifetime mismatch in closure |
| E0596 | Cannot borrow `x` as mutable, it's not mutable |
| E0597 | Borrowed value does not live long enough |
| E0598 | `match` is not exhaustive |
| E0599 | No method named `X` found |
| E0600 | Cannot use `?` on `Option` in function returning `Result` |
| E0601 | `main` function not found |
| E0602 | `static` with `linkage` |
| E0603 | `use` of private item |
| E0604 | Type with no size used in `extern` |
| E0605 | Non-empty `loop` body |
| E0606 | Incompatible `as` cast |
| E0607 | Cast to unsized type |
| E0608 | Cannot index into a value of type `X` |
| E0609 | No field `X` on type `Y` |
| E0610 | Field `X` of type `Y` is private |
| E0614 | Type `X` cannot be dereferenced |
| E0615 | Attempted access of field `X` on type `Y`, but no field with that name |
| E0616 | Field `X` of struct `Y` is private |
| E0617 | `box` keyword in stable |
| E0618 | Expected function, found `X` |
| E0619 | Nested `?` operator |
| E0620 | Cast to unsized type |
| E0621 | Lifetime mismatch |
| E0622 | Lifetime parameter shadows |
| E0623 | Lifetime mismatch |
| E0624 | `unsafe` trait method |
| E0625 | `thread local` with `#[no_mangle]` |
| E0626 | `static` with `#[no_mangle]` |
| E0627 | `#[derive]` on a type with `Drop` |
| E0628 | `async` function in trait |
| E0629 | `const` generics |
| E0631 | Type mismatch in closure |
| E0635 | Unknown feature |
| E0636 | `#[cfg]` on a function argument |
| E0637 | `_` is not allowed |
| E0638 | `const` with `#[no_mangle]` |
| E0639 | Invalid `link` attribute |
| E0640 | `#[inline]` on intrinsic |
| E0641 | `#[repr]` on a union |
| E0642 | `#[track_caller]` on wrong function |
| E0643 | Method `X` has wrong signature |
| E0644 | `?` on non-`Result`/`Option` |
| E0645 | `break` with value in labeled block |
| E0646 | `box` pattern syntax |
| E0647 | `#[derive]` expansion |
| E0648 | `const` with `#[derive]` |
| E0649 | `const` with `#[repr]` |
| E0650 | `const` generic in `match` |
| E0651 | `const` generic in `if` |
| E0652 | `const` generic in `loop` |
| E0653 | `const` generic in `while` |
| E0654 | `const` generic in `for` |
| E0655 | `const` generic in `match` arm |
| E0656 | `const` generic in `if let` |
| E0657 | `const` generic in `while let` |
| E0658 | `use` of unstable feature |
| E0659 | `use` of ambiguous name |
| E0660 | `use` of invalid name |
| E0661 | `use` of invalid path |
| E0662 | `use` of `self` in use |
| E0663 | `use` of `super` in use |
| E0664 | `use` of `crate` in use |
| E0665 | `use` of `extern` in path |
| E0666 | `use` of `Self` in path |
| E0667 | `use` of `dyn` in import |
| E0668 | `use` of trait object in import |
| E0669 | `use` of `impl` in path |
| E0670 | `use` of `for` in path |
| E0671 | `use` of associated type in path |
| E0682 | `impl Trait` in const fn |
| E0683 | `impl Trait` returns `impl Trait` |
| E0684 | `impl Trait` in trait method |
| E0685 | `impl Trait` in extern fn |
| E0686 | `impl Trait` in const generics |
| E0687 | `impl Trait` in closure |
| E0688 | `impl Trait` in async fn |
| E0689 | `impl Trait` in type alias |
| E0690 | `impl Trait` in associated type |
| E0691 | `impl Trait` in `const` |
| E0692 | `impl Trait` in `static` |
| E0693 | `impl Trait` in union |
| E0694 | `impl Trait` in struct field |
| E0695 | `impl Trait` in enum variant |
| E0696 | `impl Trait` in function pointer |
| E0697 | `impl Trait` in trait object |
| E0698 | `impl Trait` in return position |
| E0699 | `impl Trait` in argument position |
| E0700 | `impl Trait` in method |
| E0701 | `impl Trait` in inherent impl |
| E0702 | `impl Trait` in trait impl |
| E0703 | `impl Trait` in extern impl |
| E0704 | `impl Trait` in const item |
| E0705 | `impl Trait` in `extern` block |
| E0706 | `impl Trait` in `#[no_mangle]` function |
| E0707 | `impl Trait` in `#[export_name]` function |
| E0708 | `impl Trait` in `#[link_name]` function |
| E0709 | `impl Trait` in `#[used]` function |
| E0710 | `impl Trait` in closure return |
| E0711 | `impl Trait` in `Fn` trait |
| E0712 | `impl Trait` in `Iterator` |
| E0713 | `impl Trait` in `Future` |
| E0714 | `impl Trait` in `Send`/`Sync` |
| E0715 | `impl Trait` in `Sized` |
| E0716 | Temporary value dropped while borrowed |
| E0717 | Unguarded use of `unsafe` |
| E0718 | `impl Trait` in `const` fn |
| E0719 | `impl Trait` in `const` fn |
| E0720 | `impl Trait` in `const` fn |
| E0721 | `impl Trait` in `const` fn |
| E0722 | `impl Trait` in `const` fn |
| E0723 | `impl Trait` in `const` fn |
| E0724 | `impl Trait` in `const` fn |
| E0725 | `impl Trait` in `const` fn |
| E0726 | `impl Trait` in `const` fn |
| E0727 | `impl Trait` in `const` fn |
| E0728 | `impl Trait` in `const` fn |
| E0729 | `impl Trait` in `const` fn |
| E0730 | `impl Trait` in `const` fn |
| E0731 | `impl Trait` in `const` fn |
| E0732 | `impl Trait` in `const` fn |
| E0733 | Recursion in `async fn` |
| E0734 | `async fn` in trait |
| E0735 | `async fn` in const |
| E0736 | `async fn` in extern |
| E0737 | `async fn` in `#[no_mangle]` |
| E0738 | `async fn` in `#[export_name]` |
| E0739 | `async fn` in `#[link_name]` |
| E0740 | `async fn` in `#[used]` |
| E0741 | `async fn` in `#[thread_local]` |
| E0742 | `async fn` in `#[repr]` |
| E0743 | `async fn` in `#[track_caller]` |
| E0744 | `async fn` in `#[inline]` |
| E0745 | `async fn` in `#[cold]` |
| E0746 | `async fn` in `#[deprecated]` |
| E0747 | `async fn` in `#[must_use]` |
| E0748 | `async fn` in `#[doc]` |
| E0749 | `async fn` in `#[cfg]` |
| E0750 | `async fn` in `#[allow]` |
| E0751 | `async fn` in `#[warn]` |
| E0752 | `async fn` in trait requires `#[async_trait]` |
| E0753 | `await` outside of `async` |
| E0754 | Non-async `fn` with `await` |
| E0755 | `await` in const |
| E0756 | `await` in static |
| E0757 | `await` in external function |
| E0758 | `await` in `#[no_mangle]` |
| E0759 | `async fn` with `#[track_caller]` |
| E0760 | `async fn` with `#[inline(never)]` |
| E0761 | `async fn` with `#[inline(always)]` |
| E0762 | `async fn` with `#[inline]` |
| E0763 | `async fn` with `#[cold]` |
| E0764 | `async fn` with `#[must_use]` |
| E0765 | `async fn` with `#[doc(hidden)]` |
| E0766 | `async fn` with `#[doc(alias)]` |
| E0767 | `async fn` with `#[doc(cfg)]` |
| E0768 | `async fn` with `#[doc(include)]` |
| E0769 | `async fn` with `#[doc(keyword)]` |
| E0770 | `async fn` with `#[doc(primitive)]` |
| E0771 | `async fn` with `#[doc(attribute)]` |
| E0772 | `async fn` with `#[doc]` |
| E0773 | `async fn` with `#[must_use]` on struct |
| E0774 | `async fn` with `#[must_use]` on enum |
| E0775 | `async fn` with `#[must_use]` on union |
| E0776 | `async fn` with `#[must_use]` on function |
| E0777 | `async fn` with `#[must_use]` on trait |
| E0778 | `async fn` with `#[must_use]` on impl |
| E0779 | `async fn` with `#[must_use]` on type |
| E0780 | `async fn` with `#[must_use]` on constant |
| E0781 | `async fn` with `#[must_use]` on static |
| E0782 | Trait objects without `dyn` |
| E0783 | `for` loop pattern |
| E0784 | `impl Trait` in `const` fn |
| E0785 | `impl Trait` in `const` fn |
| E0786 | `impl Trait` in `const` fn |

### Warnings

| Code | Description |
|------|-------------|
| W0001 | Unused `unsafe` block |
| W0002 | Unused `extern` crate |
| W0003 | Unused variable |
| W0004 | Unused import |
| W0005 | Unused function |
| W0006 | Unused `mut` |
| W0007 | Unused `return` |
| W0008 | Unused `self` |
| W0009 | Unused `type` parameter |
| W0010 | Unused lifetime parameter |
| W0011 | Unused `where` clause |
| W0012 | Unused `impl` |
| W0013 | Unused `trait` |
| W0014 | Unused `enum` |
| W0015 | Unused `struct` |
| W0016 | Unused `union` |
| W0017 | Unused `const` |
| W0018 | Unused `static` |
| W0019 | Unused `macro` |
| W0020 | Dead code |
| W0021 | Unreachable pattern |
| W0022 | Unused `Result` |
| W0023 | Unused `Option` |
| W0024 | Unnecessary `unsafe` |
| W0025 | Unnecessary `mut` |
| W0026 | Path statement with no effect |
| W0027 | Unnecessary `return` statement |
| W0028 | Unnecessary `else` |

### Deny-by-default Lints

| Code | Description |
|------|-------------|
| D0001 | `unsafe_code` used |
| D0002 | `missing_docs` |
| D0003 | `missing_copy_implementations` |
| D0004 | `missing_debug_implementations` |
| D0005 | `trivial_casts` |
| D0006 | `trivial_numeric_casts` |
| D0007 | `unused_import_braces` |
| D0008 | `unused_qualifications` |
| D0009 | `variant_size_differences` |
| D0010 | `clippy::all` |

---

## Using `rustc --explain`

Every error code has a detailed explanation available via `rustc --explain`:

```bash
# Get a detailed explanation of E0502
rustc --explain E0502
```

This prints a multi-paragraph explanation with code examples showing what went wrong and how to fix it. The explanations are part of the Rust source and are installed with `rustup component add rust-src`.

### Example Output

```text
This error occurs when an attempt is made to use a mutable reference while
an immutable reference is still active.

Erroneous code example:

let mut s = String::from("hello");
let r1 = &s;
let r2 = &mut s;
println!("{r1}");

This error cannot be compiled because using a mutable reference (`r2`)
while an immutable reference (`r1`) is still active violates the borrow
rules: you can have either one mutable reference OR any number of
immutable references, but not both simultaneously.

To fix this, ensure that the immutable reference is no longer in use
before creating the mutable reference:

let mut s = String::from("hello");
let r1 = &s;
println!("{r1}");  // r1 is no longer used after this
let r2 = &mut s;   // OK
```

### Quick Lookup Function

Add this to your shell config for quick error lookup:

```bash
# ~/.zshrc or ~/.bashrc
rust-explain() {
    if [ -z "$1" ]; then
        echo "Usage: rust-explain E0001"
        return 1
    fi
    rustc --explain "$1" | less -R
}
```

---

## Architecture Overview

The Rust compiler is organized as a series of transformations on the input source code:

```
Source Code
    │
    ▼
┌─────────────┐
│   Lexer     │  Tokenization: source → token stream
└─────────────┘
    │
    ▼
┌─────────────┐
│   Parser    │  Syntax analysis: tokens → AST (Abstract Syntax Tree)
└─────────────┘
    │
    ▼
┌─────────────┐
│  Name Res.  │  Resolve names to definitions, build modules
└─────────────┘
    │
    ▼
┌─────────────┐
│ Ast Lower   │  AST → HIR (High-Level IR)
└─────────────┘
    │
    ▼
┌─────────────┐
│   HIR       │  High-Level IR — types resolved, desugared
└─────────────┘
    │
    ▼
┌─────────────┐
│  THIR       │  Typed HIR — for borrow checking
└─────────────┘
    │
    ▼
┌─────────────┐
│ Borrow Check│  Verify ownership, borrowing, lifetimes
└─────────────┘
    │
    ▼
┌─────────────┐
│  MIR Lower  │  HIR → MIR (Mid-Level IR)
└─────────────┘
    │
    ▼
┌─────────────┐
│ MIR Opt.    │  MIR optimizations (destruction, constant prop)
└─────────────┘
    │
    ▼
┌─────────────┐
│ LLVM IR     │  MIR → LLVM IR
└─────────────┘
    │
    ▼
┌─────────────┐
│ LLVM Opt.   │  LLVM optimization passes
└─────────────┘
    │
    ▼
┌─────────────┐
│ Code Gen    │  Machine code generation
└─────────────┘
    │
    ▼
  Binary
```

### Key Components

**rustc_driver** — The main entry point. Manages the compilation pipeline.

**rustc_interface** — The API for querying the compiler. Used by rust-analyzer and other tools.

**rustc_middle** — Core data structures (Ty, Span, DefId, etc.). The "database" that all queries store results in.

**rustc_borrowck** — The borrow checker. Analyzes MIR to enforce ownership rules.

**rustc_ty_utils** — Type system utilities.

**rustc_mir_transform** — MIR optimization passes.

**rustc_codegen_ssa** — Shared code generation infrastructure (used by LLVM and Cranelift backends).

**rustc_metadata** — Handling crate metadata (.rlib, .rmeta files).

---

## Compiler IRs: HIR, MIR, LLVM IR

### HIR — High-Level IR

The HIR is a desugared, type-checked AST. It's still close to the source but with syntactic sugar removed (e.g., `for` loops desugared to `loop` + `match`, `?` desugared to `match` + early return).

View HIR:
```bash
cargo rustc -- -Z unpretty=hir
```

### THIR — Typed HIR

An intermediate representation between HIR and MIR that carries full type information. Used primarily by the borrow checker.

View THIR:
```bash
cargo rustc -- -Z unpretty=thir 2>&1 | head -100
```

### MIR — Mid-Level IR

MIR is a control-flow-graph-based IR. It has:
- Basic blocks with terminator instructions
- No nested expressions (everything is a local)
- Explicit drops
- All borrows and moves are visible

MIR is what the borrow checker analyzes and what MIR optimizations run on.

View MIR:
```bash
# Show MIR for all functions
cargo rustc -- --emit mir

# Show MIR for a specific function
cargo rustc -- --emit mir -C debuginfo=2
```

Example MIR output:
```
fn main() -> () {
    let mut _0: ();
    let _1: i32;
    let mut _2: i32;
    let mut _3: (i32, bool);
    
    bb0: {
        StorageLive(_1);
        _1 = const 42_i32;
        StorageLive(_2);
        _2 = _1;
        StorageDead(_1);
        _0 = const ();
        StorageDead(_2);
        return;
    }
}
```

### LLVM IR

The final IR before machine code generation. LLVM IR is platform-independent but much lower level than MIR.

View LLVM IR:
```bash
cargo rustc -- --emit llvm-ir

# Optimized LLVM IR
cargo rustc --release -- --emit llvm-ir
```

View generated assembly:
```bash
cargo rustc -- --emit asm

# With interleaved source
cargo rustc -- --emit asm -C debuginfo=2
```

---

## Compiler Flags for Debugging

### Verbose Flags

```bash
# Show time breakdown of compilation
cargo build --timings

# Show all invoked commands
cargo build --verbose

# Show full error output
RUST_BACKTRACE=full cargo build

# Show expanded macros in error output
cargo build --verbose 2>&1 | head -50
```

### Compiler Flags

```bash
# Emit intermediate representations
cargo rustc -- --emit mir           # MIR
cargo rustc -- --emit llvm-ir      # LLVM IR
cargo rustc -- --emit asm          # Assembly
cargo rustc -- --emit llvm-bc      # LLVM bitcode

# Show the expanded AST
cargo rustc -- -Z unpretty=ast

# Show HIR
cargo rustc -- -Z unpretty=hir

# Show THIR
cargo rustc -- -Z unpretty=thir

# Show what's inlined
cargo rustc --release -- -Z inline-mir

# Show LLVM pass output
cargo rustc --release -- -C llvm-args=-print-after-all
```

### Debug Flags

```bash
# Show MIR before and after each optimization pass
cargo rustc -- -Z dump-mir=all

# Show MIR for a specific function
cargo rustc -- -Z dump-mir=my_function

# Show borrow checker details
cargo rustc -- -Z borrowck-mir

# Show trait resolution
cargo rustc -- -Z trait-resolver=next
```

### Optimization Flags

```bash
# Disable all optimizations
cargo rustc -- -C opt-level=0

# Set optimization level (0-3, s, z)
cargo rustc --release -- -C opt-level=3

# Optimize for size
cargo rustc --release -- -C opt-level=s

# Set codegen units (1 = no parallel codegen, better optimization)
cargo rustc --release -- -C codegen-units=1

# Link-time optimization
cargo rustc --release -- -C lto

# Fat LTO (across all crates)
cargo rustc --release -- -C lto=fat

# Thin LTO
cargo rustc --release -- -C lto=thin

# Target CPU (use native features)
cargo rustc --release -- -C target-cpu=native
```

### Compile-Time Flags

```bash
# Show time spent in each pass
cargo build -Z time-passes

# Show time spent with self-profile (firefox profiler format)
cargo build -Z self-profile

# Enable incremental compilation
cargo build -C incremental=true
```

### `--cfg` Flags for Conditional Compilation

```bash
# Define custom cfg flags
cargo rustc -- --cfg 'feature = "custom"'

# Check which cfgs are active
rustc --print cfg

# Check target-specific cfgs
rustc --target x86_64-apple-darwin --print cfg
```

### Unsafe and Undefined Behavior Detection

```bash
# Enable MIRI (interpreter for detecting UB)
cargo +nightly miri run

# Enable sanitizers
RUSTFLAGS="-Z sanitizer=address" cargo run
RUSTFLAGS="-Z sanitizer=thread" cargo run
RUSTFLAGS="-Z sanitizer=memory" cargo run
RUSTFLAGS="-Z sanitizer=leak" cargo run
```

---

## Appendix: `.cargo/config.toml` for Daily Use

```toml
# ~/.cargo/config.toml or .cargo/config.toml in the project
[alias]
check-all = "check --workspace --all-targets"
test-all  = "test --workspace"
build-rel = "build --release"
expand    = "expand"
fix       = "fix --allow-dirty"
watch-test = "watch -x 'test --workspace'"
watch-check = "watch -x 'check --workspace'"

[build]
rustflags = ["-D", "warnings"]

[target.'cfg(all())']
rustflags = ["-C", "target-cpu=native"]
```

---

*The compiler catches bugs at compile time that would be runtime nightmares in any other language. Every error is a lesson. Every warning is an opportunity. Read them, learn from them, and your Rust code will be better for it.*
