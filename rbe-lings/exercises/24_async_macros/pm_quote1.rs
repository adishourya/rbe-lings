// GOAL
//   Practise generating code with `quote!`: interpolating with `#var`, building identifiers with
//   `format_ident!`, parsing a type with `syn::parse_str`, and repetition with `#(...),*`.
//
//   These are plain functions returning `proc_macro2::TokenStream`: the building blocks of a
//   procedural macro, testable without a proc-macro crate. The tests compare token streams.
//
// DO
//   1. Write the body of `getter`: build the identifiers with `format_ident!`, parse `ty` into a
//      `syn::Type` with `syn::parse_str`, and `quote!` the function
//      `pub fn get_<field>(&self) -> &<ty> { &self.<field> }`.
//   2. Write the body of `simple_enum`: generate the enum and its impl, exactly like the expected
//      output in the `enums` test. Use `#(...),*` repetition for the variants, and watch how the
//      array length is printed.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS
//   The code that `getter` generates, on one line, and then the code of `simple_enum`. The tests
//   show what it should be.
//
// `rbe` also runs the tests at the bottom of this file.

use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};

// Generates `pub fn get_<field>(&self) -> &<ty> { &self.<field> }`.
fn getter(field: &str, ty: &str) -> TokenStream {
    // TODO (1): build the identifiers with `format_ident!`, parse `ty` into a `syn::Type`
    // with `syn::parse_str`, and `quote!` the function.
    todo!()
}

// Generates a fieldless enum, an `ALL` array of its variants and a `name` method.
fn simple_enum(name: &str, variants: &[&str]) -> TokenStream {
    // TODO (2): generate the enum and its impl, like the expected output in the `enums` test.
    // Use `#(...),*` repetition for the variants, and watch how the array length is printed.
    todo!()
}

fn main() {
    println!("{}", getter("name", "String"));
    println!("{}", simple_enum("Color", &["Red", "Green"]));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Compares token streams by their normalised string form: whitespace and line breaks in
    // the source don't matter, only the tokens.
    fn same(actual: TokenStream, expected: TokenStream) {
        assert_eq!(actual.to_string(), expected.to_string());
    }

    #[test]
    fn getters() {
        same(
            getter("name", "String"),
            quote! { pub fn get_name(&self) -> &String { &self.name } },
        );
        same(
            getter("bytes", "Vec<u8>"),
            quote! { pub fn get_bytes(&self) -> &Vec<u8> { &self.bytes } },
        );
        // It is a real function item.
        syn::parse2::<syn::ImplItemFn>(getter("x", "f64")).unwrap();
    }

    #[test]
    fn enums() {
        same(
            simple_enum("Color", &["Red", "Green", "Blue"]),
            quote! {
                #[derive(Debug, Clone, Copy, PartialEq)]
                pub enum Color { Red, Green, Blue }

                impl Color {
                    pub const ALL: [Color; 3] = [Color::Red, Color::Green, Color::Blue];

                    pub fn name(&self) -> &'static str {
                        match self {
                            Color::Red => "Red",
                            Color::Green => "Green",
                            Color::Blue => "Blue"
                        }
                    }
                }
            },
        );
        syn::parse2::<syn::File>(simple_enum("Empty", &[])).unwrap();
    }
}
