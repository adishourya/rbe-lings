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

    let field_names: Vec<String> = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => fields
                .named
                .iter()
                .map(|f| f.ident.as_ref().unwrap().to_string())
                .collect(),
            // Tuple fields are named by position, like `self.0`.
            Fields::Unnamed(fields) => (0..fields.unnamed.len()).map(|i| i.to_string()).collect(),
            Fields::Unit => Vec::new(),
        },
        _ => panic!("Describe only works on structs"),
    };

    // `struct Wrapper<T: Clone> where T: Debug` needs `impl<T: Clone> Describe for Wrapper<T>
    // where T: Debug`. `split_for_impl` returns exactly those three pieces; forgetting the
    // generics is the most common bug in hand-written derives.
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    quote! {
        impl #impl_generics Describe for #name #ty_generics #where_clause {
            fn type_name() -> &'static str {
                #name_str
            }
            fn field_names() -> &'static [&'static str] {
                &[#(#field_names),*]
            }
        }
    }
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
