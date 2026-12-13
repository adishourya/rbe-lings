use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};

// Generates `pub fn get_<field>(&self) -> &<ty> { &self.<field> }`.
fn getter(field: &str, ty: &str) -> TokenStream {
    // An identifier is not a string: `format_ident!` builds a real `Ident` token. Interpolating
    // the `&str` itself would produce a string literal, `"name"`.
    let field_ident = format_ident!("{field}");
    let getter_ident = format_ident!("get_{field}");
    // A type is many tokens (`Vec<u8>`, `&'static str`...), so parse it rather than make an ident.
    let ty: syn::Type = syn::parse_str(ty).expect("not a type");
    quote! {
        pub fn #getter_ident(&self) -> &#ty {
            &self.#field_ident
        }
    }
}

// Generates a fieldless enum, an `ALL` array of its variants and a `name` method.
fn simple_enum(name: &str, variants: &[&str]) -> TokenStream {
    let name = format_ident!("{name}");
    let idents: Vec<_> = variants.iter().map(|v| format_ident!("{v}")).collect();
    // A plain `usize` would interpolate as `3usize`. Valid Rust, but not what a human writes:
    // an unsuffixed literal reads (and compares) as just `3`.
    let count = Literal::usize_unsuffixed(variants.len());
    // `#(...),*` repeats once per element of every iterator interpolated inside it, so
    // `idents` and `variants` advance in lockstep, while `#name` (not a list) is repeated as is.
    quote! {
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub enum #name {
            #(#idents),*
        }

        impl #name {
            pub const ALL: [#name; #count] = [#(#name::#idents),*];

            pub fn name(&self) -> &'static str {
                match self {
                    #(#name::#idents => #variants),*
                }
            }
        }
    }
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
