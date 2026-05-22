# Rust Macros

**File:** `src/main.rs`

## What Are Macros?

Macros are **code that writes code** (metaprogramming). Unlike functions, macros operate at the **syntax level** — they receive a token stream and produce new code. Rust has two macro systems:

| System | Mechanism | Use Case |
|---|---|---|
| **Declarative macros** (`macro_rules!`) | Pattern matching on token trees | Repetitive code, custom syntax |
| **Procedural macros** | Rust functions operating on `TokenStream` | `#[derive]`, custom attributes, function-like macros |

---

## Declarative Macros: `macro_rules!`

A `macro_rules!` macro matches input against patterns and produces replacement code:

```rust
macro_rules! say_hello {
    () => {
        println!("Hello!");
    };
}

say_hello!(); // expands to println!("Hello!");
```

### Structure

```
macro_rules! name {
    (pattern) => { expansion };
    (pattern) => { expansion };
}
```

---

## Captures (Metavariables)

Patterns can capture parts of the input using `$name:kind`:

| Kind | Matches | Example |
|---|---|---|
| `:expr` | An expression | `2 + 2`, `foo()` |
| `:ident` | An identifier | `foo`, `my_var` |
| `:ty` | A type | `i32`, `Vec<String>` |
| `:stmt` | A statement | `let x = 1;` |
| `:block` | A block | `{ foo(); bar() }` |
| `:pat` | A pattern | `Some(x)`, `_` |
| `:tt` | A token tree | Any single token or group |
| `:literal` | A literal | `42`, `"hello"` |
| `:lifetime` | A lifetime | `'a` |
| `:vis` | A visibility | `pub`, `pub(crate)` |

```rust
macro_rules! create_function {
    ($name:ident, $body:expr) => {
        fn $name() {
            println!("{}", $body);
        }
    };
}

create_function!(greet, "hello world");
greet(); // prints "hello world"
```

---

## Repetition

Use `$()` to match repeated patterns, with `*`, `+`, or `?` quantifiers:

```rust
macro_rules! vec_of_strings {
    ($($x:expr),* $(,)?) => {
        {
            let mut v = Vec::new();
            $(
                v.push($x.to_string());
            )*
            v
        }
    };
}

let v = vec_of_strings!("a", "b", "c");
```

### Separator and Repetition Patterns

```rust
// Custom separator:
macro_rules! make_tuple {
    ($($x:expr),+ $(,)?) => {
        ($($x,)+)
    };
}

const T: (i32, i32, i32) = make_tuple!(1, 2, 3);
```

Repetition can include multiple variables with the same repetition count:

```rust
macro_rules! make_map {
    ($($key:expr => $value:expr),* $(,)?) => {{
        let mut map = std::collections::HashMap::new();
        $(map.insert($key, $value);)*
        map
    }};
}
```

---

## Hygiene

Rust macros are **hygienic** — they cannot accidentally capture or shadow variables from the calling scope:

```rust
macro_rules! set_x {
    ($val:expr) => {
        let x = $val; // This x does NOT shadow the caller's x
    };
}

let x = 10;
set_x!(42);
println!("{}", x); // prints 10, not 42
```

To refer to the caller's scope, pass the identifier explicitly:

```rust
macro_rules! set_var {
    ($var:ident, $val:expr) => {
        $var = $val;
    };
}
```

### `$crate`

Always use `$crate` when referring to items from the defining crate to avoid path resolution issues:

```rust
macro_rules! my_vec {
    ($($x:expr),*) => {
        // $crate ensures we use std's Vec, not some other Vec
        $crate::vec![$($x),*]
    };
}
```

---

## Common Built-in Macros

| Macro | Purpose |
|---|---|
| `println!` / `print!` | Formatted output to stdout |
| `eprintln!` / `eprint!` | Formatted output to stderr |
| `format!` | Create a `String` from a format string |
| `vec!` | Create a `Vec` from element literals |
| `assert!` / `assert_eq!` / `assert_ne!` | Runtime assertions |
| `panic!` | Unrecoverable error |
| `todo!` / `unimplemented!` | Placeholder for incomplete code |
| `matches!` | Check if a value matches a pattern |
| `cfg!` | Compile-time configuration check |
| `include_str!` / `include_bytes!` | Embed file contents at compile time |

---

## Debugging Macros

### `trace_macros!`

Enable macro tracing on nightly:

```rust
#![feature(trace_macros)]

trace_macros!(true);
// See each macro expansion step
```

### `log_syntax!`

Print the token stream at compile time (nightly):

```rust
#![feature(log_syntax)]

macro_rules! log_expr {
    ($e:expr) => {
        log_syntax!($e);
        $e
    };
}
```

### `stringify!`

View the expanded code as a string — useful for debugging macro patterns:

```rust
macro_rules! check_expr {
    ($e:expr) => {
        println!("{} = {}", stringify!($e), $e);
    };
}

check_expr!(2 + 2); // prints "2 + 2 = 4"
```

### The `macroexpand` Approach

Use `cargo expand` (from `cargo-expand`) to see the post-expansion code:

```bash
cargo install cargo-expand
cargo expand
```

---

## When to Use Macros vs Functions

| Use Macros When | Use Functions When |
|---|---|
| You need to operate on syntax, not values | You operate on runtime values |
| You need to generate repetitive boilerplate | You need type-safe abstractions |
| You need to handle types that cannot be expressed with generics | You can express the abstraction with generics and traits |
| The code cannot be written with function calls (e.g., `vec![]`) | The abstraction is straightforward |
| You need compile-time computation via `$crate` references | You don't need the caller's context |

**Rule of thumb:** Prefer functions over macros. Macros are harder to debug, test, and maintain. Reach for macros only when functions cannot do the job.

---

## Related: Procedural Macros

Declarative macros (`macro_rules!`) pattern-match on token trees. **Procedural macros** are full Rust functions that operate on `TokenStream` at compile time:

```rust
// Requires external crate (proc-macro)
#[proc_macro_derive(MyTrait)]
pub fn my_trait_derive(input: TokenStream) -> TokenStream {
    // Parse the input and generate impl
}
```

Three kinds of procedural macros:
1. **`#[derive]` macros** — auto-implement traits
2. **Attribute macros** — custom attributes on items
3. **Function-like macros** — `my_macro!(...)` that work on arbitrary token streams

Popular proc-macro crates: `serde`, `thiserror`, `async-trait`, `strum`.

---

## Running

```bash
cargo run -p intermediate-macros
```
