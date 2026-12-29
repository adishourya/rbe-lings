// GOAL
//   Practise helper attributes on a derive (`#[describe(skip)]`, `#[describe(rename = "x")]`),
//   parsed with `Attribute::parse_nested_meta`, ignoring other crates' attributes, and returning
//   `syn::Result` instead of panicking.
//
// DO
//   1. Write the body of `field_options`: go through `field.attrs`, skip the ones whose path isn't
//      `describe`, and use `attr.parse_nested_meta` to read `skip` and `rename = "..."`. Anything
//      else is an error made with `meta.error(...)`, with the message the `bad_options` test
//      expects.
//   2. In `derive_describe`, collect the names to list: leave out `skip`ped fields, and use
//      `rename` when given. Propagate attribute errors with `?`.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   impl Describe for User { fn field_names () -> & 'static [& 'static str] { & ["id"] } }
//
// `rbe` also runs the tests at the bottom of this file.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Field, Fields, LitStr};

// What `#[describe(...)]` on one field asked for.
#[derive(Debug, Default, PartialEq)]
struct FieldOpts {
    skip: bool,
    rename: Option<String>,
}

// Reads every `#[describe(...)]` on a field. Other attributes (`#[serde(...)]`, doc comments,
// which are `#[doc = "..."]`) belong to someone else: a derive must ignore them, not reject them.
fn field_options(field: &Field) -> syn::Result<FieldOpts> {
    // TODO (1): go through `field.attrs`, skip the ones whose path isn't `describe`, and use
    // `attr.parse_nested_meta` to read `skip` and `rename = "..."`. Anything else is an error
    // made with `meta.error(...)`, with the message the `bad_options` test expects.
    todo!()
}

pub trait Describe {
    fn field_names() -> &'static [&'static str];
}

fn derive_describe(input: TokenStream) -> syn::Result<TokenStream> {
    let input: DeriveInput = syn::parse2(input)?;
    let name = &input.ident;
    let Data::Struct(data) = &input.data else {
        panic!("Describe only works on structs")
    };
    let Fields::Named(fields) = &data.fields else {
        panic!("Describe needs named fields")
    };
    // TODO (2): collect the names to list: skip `skip`ped fields, use `rename` when given.
    // Propagate attribute errors with `?`.
    let names: Vec<String> = todo!();
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics Describe for #name #ty_generics #where_clause {
            fn field_names() -> &'static [&'static str] {
                &[#(#names),*]
            }
        }
    })
}

fn main() {
    let out = derive_describe(quote! {
        struct User { id: u32, #[describe(skip)] password: String }
    });
    println!("{}", out.unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    #[test]
    fn options() {
        let f: Field = parse_quote!(#[describe(skip)] a: u8);
        assert_eq!(
            field_options(&f).unwrap(),
            FieldOpts {
                skip: true,
                rename: None
            }
        );
        let f: Field = parse_quote!(#[describe(rename = "b2")] #[serde(skip)] b: u8);
        let want = FieldOpts {
            skip: false,
            rename: Some("b2".into()),
        };
        assert_eq!(field_options(&f).unwrap(), want);
        let f: Field = parse_quote!(#[describe(skip, rename = "c2")] c: u8);
        let want = FieldOpts {
            skip: true,
            rename: Some("c2".into()),
        };
        assert_eq!(field_options(&f).unwrap(), want);
        let f: Field = parse_quote!(#[doc = "plain"] d: u8);
        assert_eq!(field_options(&f).unwrap(), FieldOpts::default());
    }

    #[test]
    fn bad_options() {
        let f: Field = parse_quote!(#[describe(hide)] a: u8);
        let err = field_options(&f).unwrap_err();
        assert_eq!(
            err.to_string(),
            "unknown describe option, expected `skip` or `rename`"
        );
        let f: Field = parse_quote!(#[describe(rename = 5)] a: u8);
        assert!(field_options(&f).is_err());
    }

    #[test]
    fn expansion() {
        let input = quote! {
            #[derive(Describe)]
            struct User {
                id: u32,
                #[describe(rename = "login")]
                name: String,
                #[describe(skip)]
                password: String,
            }
        };
        let expected: syn::ItemImpl = parse_quote! {
            impl Describe for User {
                fn field_names() -> &'static [&'static str] { &["id", "login"] }
            }
        };
        let actual: syn::ItemImpl = syn::parse2(derive_describe(input).unwrap()).unwrap();
        assert_eq!(actual, expected);
        let bad = quote! { struct S { #[describe(oops)] x: u8 } };
        assert!(derive_describe(bad).is_err());
    }
}
