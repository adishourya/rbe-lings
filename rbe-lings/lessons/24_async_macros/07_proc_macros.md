# Procedural macros with syn and quote

`macro_rules!` macros match patterns of tokens and paste templates. That covers a lot, but not
everything: you can't look at a struct's field list and generate a method per field, or report
a precise error when an input is wrong. *Procedural macros* can. A proc macro is a Rust
function that the compiler runs at compile time: it receives tokens and returns tokens.

## The three kinds

```rust,ignore
// #[derive(Describe)] on a struct, enum or union: appends new items after it
#[proc_macro_derive(Describe, attributes(describe))]
pub fn derive_describe(input: TokenStream) -> TokenStream { ... }

// #[route(GET, "/")] fn index() {}: replaces the item it is attached to
#[proc_macro_attribute]
pub fn route(attr: TokenStream, item: TokenStream) -> TokenStream { ... }

// sql!(SELECT * FROM users): a function-like macro, replaces the call
#[proc_macro]
pub fn sql(input: TokenStream) -> TokenStream { ... }
```

They must live in their own crate with `proc-macro = true` in `Cargo.toml`:

```toml
[lib]
proc-macro = true

[dependencies]
syn = { version = "2", features = ["full"] }
quote = "1"
proc-macro2 = "1"
```

The compiler builds that crate for the *host* and loads it as a compiler plugin while
compiling the crates that use it. A proc-macro crate can export only macros, which is why the
trait a derive implements usually lives in a companion library crate (`serde` and
`serde_derive`), often re-exported from it so users add one dependency.

## Testable macros: the proc_macro2 split

The `proc_macro::TokenStream` the compiler passes in only exists inside a running proc macro:
you can't construct one in a unit test or a normal program. So everybody writes the logic
against `proc_macro2::TokenStream`, a drop-in type that works anywhere, and keeps the real
entry point a one-line wrapper:

```rust,ignore
// in the proc-macro crate
#[proc_macro_derive(Describe)]
pub fn derive_describe(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    my_logic::derive_describe(input.into()).into() // From conversions both ways
}
```

That is the shape of every exercise in this part: a plain function from `proc_macro2` tokens to
`proc_macro2` tokens, tested by looking at what it generates. The course's capstone has a real
derive crate that wraps functions like these.

## syn: tokens to syntax tree

A `TokenStream` is a flat sequence of identifiers, literals, punctuation and delimited groups.
[`syn`](https://docs.rs/syn) parses it into a syntax tree. For derives, the entry type is
`DeriveInput`:

```rust,ignore
let input: syn::DeriveInput = syn::parse2(tokens)?;
input.ident     // the type's name, an `Ident`
input.generics  // `<'a, T: Clone>` and the `where` clause
input.attrs     // attributes on the item
input.data      // Data::Struct(DataStruct { fields, .. }) | Data::Enum(..) | Data::Union(..)
```

A struct's `fields` is `Fields::Named` (`{ x: f64 }`), `Fields::Unnamed` (`(f64, f64)`) or
`Fields::Unit`; each `Field` has `ident: Option<Ident>`, `ty: Type`, `vis` and `attrs`.
`syn::parse_str::<syn::Type>("Vec<u8>")` and `parse_quote!(...)` parse any syntax node from a
string or from inline tokens, which is great in tests.

## quote: syntax back to tokens

[`quote!`](https://docs.rs/quote) is a quasi-quoter: you write the Rust you want, and `#name`
interpolates any value that implements `ToTokens` (idents, types, expressions, other token
streams, strings and numbers as literals):

```rust
use quote::{format_ident, quote};

fn main() {
    let name = format_ident!("Point");
    let fields = ["x", "y"];
    let getters = fields.iter().map(|f| format_ident!("get_{f}"));
    let tokens = quote! {
        impl #name {
            #( pub fn #getters(&self) {} )*
            const FIELDS: &[&str] = &[#(#fields),*];
        }
    };
    println!("{tokens}");
}
```

- `format_ident!` builds an identifier. Interpolating a `String` gives a string *literal*
  (`"x"`), not an identifier: a classic mix-up.
- `#( ... )*` repeats its contents once per item of every iterator interpolated inside;
  `#(...),*` puts commas between the repetitions.
- Interpolated integers keep their type suffix (`3usize`). Use
  `proc_macro2::Literal::usize_unsuffixed(3)` when you want a plain `3`.

## Keeping the user's generics

A derive on `struct Wrapper<'a, T: Clone> where T: Debug` must generate
`impl<'a, T: Clone> Trait for Wrapper<'a, T> where T: Debug`. syn does the splitting:

```rust,ignore
let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
quote! { impl #impl_generics Describe for #name #ty_generics #where_clause { ... } }
```

## Testing generated code

Comparing token streams as strings is easy (`tokens.to_string()` normalises whitespace).
Parsing the output back with syn and comparing syntax trees (with syn's `extra-traits`
feature for `PartialEq` and `Debug`) is more robust, and also proves the output is valid Rust.
Tools like `cargo expand` show what a real macro expands to in a real crate.

## See also

- [The Reference: procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html)
- [The Book: macros](https://doc.rust-lang.org/book/ch20-05-macros.html)
- [`syn` docs](https://docs.rs/syn) (see `DeriveInput`), [`quote` docs](https://docs.rs/quote)
- [dtolnay's proc-macro workshop](https://github.com/dtolnay/proc-macro-workshop): five
  realistic macros to build, from the author of syn and quote
