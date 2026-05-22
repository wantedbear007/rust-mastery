# Procedural Macros

## Module Overview

This module covers Rust's **procedural macros** (proc macros), which are functions that run at compile time and transform Rust code. Unlike `macro_rules!` declarative macros, proc macros operate on token streams and can perform arbitrary computation. They power `#[derive(...)]`, custom attributes, and function-like macros like `println!`. Understanding proc macros lets you build powerful code generation tools.

## Theory

### The Three Kinds of Proc Macros

Rust supports three types of procedural macros:

1. **Derive macros** — `#[derive(MyTrait)]` — Generate trait implementations based on struct/enum definitions
2. **Attribute macros** — `#[my_attribute]` — Transform the item they are attached to
3. **Function-like macros** — `my_macro!(...)` — Transform the input tokens into output tokens

All three operate on `TokenStream` → `TokenStream` transformations.

### TokenStream

The fundamental type in proc macros is `TokenStream`:

```rust
use proc_macro::TokenStream;

#[proc_macro_derive(MyDerive)]
pub fn my_derive(input: TokenStream) -> TokenStream {
    // input is the token stream of the struct/enum
    // Return the token stream of the generated code
    input
}
```

Internally, a `TokenStream` is a sequence of tokens: identifiers, literals, punctuation, groups (delimited by `()`, `[]`, `{}`). You can iterate over it, match patterns, and construct new token streams.

### Derive Macros

Derive macros are the most common type. They receive the item (struct, enum, union) they're attached to and must return the same item plus any additional implementations:

```rust
use proc_macro::TokenStream;

#[proc_macro_derive(HelloMacro)]
pub fn hello_macro_derive(input: TokenStream) -> TokenStream {
    // Parse the input to extract the type name and fields
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    // Generate an impl block
    let expanded = quote! {
        impl HelloMacro for #name {
            fn hello_macro() {
                println!("Hello, Macro! My name is {}!", stringify!(#name));
            }
        }
    };
    expanded.into()
}
```

```rust
// Usage
#[derive(HelloMacro)]
struct Pancakes;

Pancakes::hello_macro(); // Prints: Hello, Macro! My name is Pancakes!
```

### Attribute Macros

Attribute macros transform the item they're attached to:

```rust
#[proc_macro_attribute]
pub fn route(attr: TokenStream, item: TokenStream) -> TokenStream {
    // attr: the arguments to the attribute (e.g., "/users" in #[route("/users")])
    // item: the item the attribute is attached to (e.g., the function)
    // Return the transformed item
    item
}
```

Usage:

```rust
#[route(GET, "/users")]
fn list_users() -> Vec<User> { /* ... */ }
```

The macro receives the function definition and can wrap it, modify it, or generate additional code.

### Function-like Macros

These look like function calls but operate at compile time:

```rust
#[proc_macro]
pub fn sql(input: TokenStream) -> TokenStream {
    // Parse the SQL query at compile time
    // Validate syntax, generate optimized code
    // Return tokens for executing the query
}
```

Usage:

```rust
let user = sql!("SELECT * FROM users WHERE id = ?", user_id)?;
```

### The syn and quote Crates

Almost all proc macros use two helper crates:

- **`syn`** — Parses a `TokenStream` into a parsed Rust syntax tree (`DeriveInput`, `ItemFn`, `Expr`, etc.)
- **`quote`** — Converts Rust expressions back into a `TokenStream` using a template-like syntax

```rust
use syn::{parse_macro_input, DeriveInput};
use quote::quote;

#[proc_macro_derive(MyTrait)]
pub fn my_trait_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let expanded = quote! {
        impl MyTrait for #name {
            fn my_method() {
                println!("Generated method for {}", stringify!(#name));
            }
        }
    };
    TokenStream::from(expanded)
}
```

### A Practical Example: Builder Pattern

A derive macro that generates a builder pattern:

```rust
use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Data};

#[proc_macro_derive(Builder)]
pub fn builder_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;
    let builder_name = syn::Ident::new(&format!("{}Builder", name), name.span());

    let fields = match &input.data {
        Data::Struct(data) => &data.fields,
        _ => panic!("Builder only supports structs"),
    };

    let field_names: Vec<_> = fields.iter().map(|f| &f.ident).collect();
    let field_types: Vec<_> = fields.iter().map(|f| &f.ty).collect();

    let expanded = quote! {
        struct #builder_name {
            #( #field_names: Option<#field_types>, )*
        }

        impl #builder_name {
            #(
                fn #field_names(mut self, value: #field_types) -> Self {
                    self.#field_names = Some(value);
                    self
                }
            )*

            fn build(self) -> #name {
                #name {
                    #( #field_names: self.#field_names.unwrap(), )*
                }
            }
        }

        impl #name {
            fn builder() -> #builder_name {
                #builder_name {
                    #( #field_names: None, )*
                }
            }
        }
    };
    expanded.into()
}
```

### Testing Proc Macros

Proc macros must be in a separate crate with `proc-macro = true` in Cargo.toml. They cannot be tested with `#[test]` in the same crate, but you can use `trybuild` for integration tests:

```rust
// tests/integration.rs
#[test]
fn test_builder() {
    let t = trybuild::TestCases::new();
    t.pass("tests/cases/simple.rs"); // compile and run
    t.compile_fail("tests/cases/fail.rs"); // expect compilation error
}
```

## Common Mistakes

1. **Proc macros in the wrong crate** — They must be in a separate crate with `proc-macro = true` in `Cargo.toml`. They cannot export anything else.
2. **Not handling hygiene** — Identifiers generated by macros use call-site hygiene by default. Use `Span::call_site()` to prevent collisions.
3. **Panicking instead of returning compile error** — Use `syn::Error` or `compile_error!` macro for graceful failures, not `panic!`.
4. **Not supporting generics and lifetimes** — A robust derive macro must handle generic parameters, where clauses, and lifetime annotations.
5. **Re-export issues** — Helper types used by the generated code must be re-exported or available to the caller.

## Related Modules

- **serialization** — `#[derive(Serialize, Deserialize)]` is a proc macro
- **async_traits** — `#[async_trait]` is a proc macro that transforms trait definitions
- **exercises** — Writing custom derive macros as practice

## Learning Outcomes

- Build a derive macro that generates trait implementations
- Write attribute macros for code transformation
- Use `syn` to parse Rust syntax trees
- Use `quote` to generate token streams
- Handle errors gracefully in proc macros
- Understand macro hygiene and span manipulation

## Interview Questions

1. What are the three types of procedural macros in Rust?
2. How does a derive macro differ from an attribute macro?
3. What is `TokenStream` and why is it the fundamental type?
4. What are the `syn` and `quote` crates used for?
5. Why must proc macros be in a separate crate?
6. What is macro hygiene and how does Rust handle it?
7. How would you test a procedural macro?

## Keywords

`proc_macro`, `TokenStream`, `derive macro`, `attribute macro`, `function-like macro`, `syn`, `quote`, `parse_macro_input!`, `DeriveInput`, `ItemFn`, `Span`, `call_site`, `macro hygiene`, `code generation`, `compile-time`, `trybuild`, `#[proc_macro_derive]`, `#[proc_macro_attribute]`, `#[proc_macro]`
