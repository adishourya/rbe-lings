// GOAL
//   Practise the logic of a derive macro: parse the input with `syn::DeriveInput`, walk the
//   struct's fields, and generate an `impl` with `quote!`, keeping the struct's generics.
//
//   `derive_describe` is what would sit inside `#[proc_macro_derive(Describe)]`. For
//   `struct Point { x: f64, y: f64 }` it should generate
//       impl Describe for Point {
//           fn type_name() -> &'static str { "Point" }
//           fn field_names() -> &'static [&'static str] { &["x", "y"] }
//       }
//
// DO
//   1. In `derive_describe`, collect the field names as strings: the identifiers of named fields,
//      "0", "1", ... for tuple fields, nothing for a unit struct. Panic on enums and unions.
//   2. Then generate the impl. Keep the struct's generics (lifetimes, bounds, `where` clause): see
//      `Generics::split_for_impl`. Interpolate the names with `#(...),*`.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS
//   Point ["_x", "_y"]
//   Then, on one line, the code that `derive_describe` generates: an `impl Describe for Point` like
//   the one written by hand in this file.
//
// `rbe` also runs the tests at the bottom of this file.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields};

// The trait the derive implements. In a real project it lives in the library crate, and the
// macro lives in a separate `proc-macro = true` crate that re-exports nothing but the macro.
pub trait Describe {
    fn type_name() -> &'static str;
    fn field_names() -> &'static [&'static str];
}

// The body of `#[proc_macro_derive(Describe)]`: struct tokens in, impl tokens out.
fn derive_describe(input: TokenStream) -> TokenStream {
    // A derive always receives a struct, enum or union item; `DeriveInput` is syn's view of it.
    // (Turning a parse failure into a nice compile error comes in a later lesson.)
    let input: DeriveInput = syn::parse2(input).expect("not a struct, enum or union");
    let name = &input.ident;
    let name_str = name.to_string();

    // TODO (1): collect the field names as strings: the identifiers of named fields, "0", "1",
    // ... for tuple fields, nothing for a unit struct. Panic on enums and unions.
    let field_names: Vec<String> = todo!();

    // TODO (2): generate the impl. Keep the struct's generics (lifetimes, bounds, `where`
    // clause): see `Generics::split_for_impl`. Interpolate the names with `#(...),*`.
    let _ = (&name_str, &field_names);
    todo!()
}

// What the generated impl does, written by hand for a struct, so `main` has something to run.
struct Point {
    _x: f64,
    _y: f64,
}

impl Describe for Point {
    fn type_name() -> &'static str {
        "Point"
    }
    fn field_names() -> &'static [&'static str] {
        &["_x", "_y"]
    }
}

fn main() {
    println!("{} {:?}", Point::type_name(), Point::field_names());
    let generated = derive_describe(quote! { struct Point { _x: f64, _y: f64 } });
    println!("{generated}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::{ItemImpl, parse_quote};

    // Parsing the output back and comparing syntax trees ignores formatting and checks that
    // the macro produced a valid impl block.
    fn expand(input: TokenStream) -> ItemImpl {
        syn::parse2(derive_describe(input)).expect("output is not an impl block")
    }

    #[test]
    fn named_fields() {
        let expected: ItemImpl = parse_quote! {
            impl Describe for Point {
                fn type_name() -> &'static str { "Point" }
                fn field_names() -> &'static [&'static str] { &["x", "y"] }
            }
        };
        assert_eq!(
            expand(quote! { struct Point { x: f64, pub y: f64 } }),
            expected
        );
    }

    #[test]
    fn tuple_and_unit() {
        let expected: ItemImpl = parse_quote! {
            impl Describe for Pair {
                fn type_name() -> &'static str { "Pair" }
                fn field_names() -> &'static [&'static str] { &["0", "1"] }
            }
        };
        assert_eq!(expand(quote! { struct Pair(u8, u8); }), expected);
        let expected: ItemImpl = parse_quote! {
            impl Describe for Unit {
                fn type_name() -> &'static str { "Unit" }
                fn field_names() -> &'static [&'static str] { &[] }
            }
        };
        assert_eq!(expand(quote! { struct Unit; }), expected);
    }

    #[test]
    fn generics_are_kept() {
        let expected: ItemImpl = parse_quote! {
            impl<'a, T: Clone> Describe for Wrapper<'a, T> where T: std::fmt::Debug {
                fn type_name() -> &'static str { "Wrapper" }
                fn field_names() -> &'static [&'static str] { &["inner", "label"] }
            }
        };
        let input = quote! {
            #[derive(Describe)]
            struct Wrapper<'a, T: Clone = u8> where T: std::fmt::Debug {
                inner: T,
                label: &'a str,
            }
        };
        assert_eq!(expand(input), expected);
    }
}
