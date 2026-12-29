// GOAL
//   Practise reporting errors from a macro: `syn::Error::new_spanned` to point at the offending
//   tokens, `Error::combine` to report several at once, and `into_compile_error` to turn them into
//   `compile_error!` invocations instead of panicking.
//
// DO
//   1. In `expand`, don't panic: return a `syn::Error` built with `Error::new_spanned`, using the
//      messages above it. Span enum and union errors on the `enum` or `union` keyword token, and
//      the unnamed-fields error on the fields.
//   2. In the loop of `expand`, don't stop at the first bad attribute: gather them all into
//      `errors` (`Error::combine`), and return them after the loop.
//   3. Write the body of `derive_describe`: parse, expand, and turn any error into tokens with
//      `into_compile_error`.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   impl Describe for P { fn field_names () -> & 'static [& 'static str] { & ["x"] } }
//   :: core :: compile_error ! { "Describe can't be derived for enums: use it on a struct" }
//
// `rbe` also runs the tests at the bottom of this file.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Error, Fields};

const ENUM_MSG: &str = "Describe can't be derived for enums: use it on a struct";
const UNION_MSG: &str = "Describe can't be derived for unions";
const UNNAMED_MSG: &str = "Describe needs named fields";
const ATTR_MSG: &str = "unknown describe option, expected `skip`";

pub trait Describe {
    fn field_names() -> &'static [&'static str];
}

// All the checking and generating, as a function that can fail. `Result` lets every helper use
// `?`, and keeps the conversion to tokens in one place.
fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
    // TODO (1): don't panic: return a `syn::Error` built with `Error::new_spanned`, using the
    // messages above. Span enum/union errors on the `enum`/`union` keyword token, and the
    // unnamed-fields error on the fields.
    let fields = match &input.data {
        Data::Struct(data) => &data.fields,
        _ => panic!("not a struct"),
    };
    let Fields::Named(named) = fields else {
        panic!("{UNNAMED_MSG}");
    };

    // Report EVERY bad attribute at once, not just the first: users fix them all in one go.
    let mut errors: Option<Error> = None;
    let mut names = Vec::new();
    for field in &named.named {
        let mut skip = false;
        for attr in field.attrs.iter().filter(|a| a.path().is_ident("describe")) {
            let parsed = attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("skip") {
                    skip = true;
                    Ok(())
                } else {
                    Err(meta.error(ATTR_MSG))
                }
            });
            // TODO (2): don't stop at the first bad attribute: gather them all into `errors`
            // (`Error::combine`), and return them after the loop.
            parsed?;
        }
        if !skip {
            names.push(field.ident.as_ref().unwrap().to_string());
        }
    }
    let _ = &mut errors;

    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        impl #impl_generics Describe for #name #ty_generics #where_clause {
            fn field_names() -> &'static [&'static str] {
                &[#(#names),*]
            }
        }
    })
}

// The `#[proc_macro_derive]` body. A proc macro must return tokens, never a `Result`, and
// panicking gives the user a vague "proc-macro derive panicked". Instead an error becomes
// `::core::compile_error! { "message" }` with the error's span: the compiler then reports the
// message at that place, like any built-in error. Combined errors become several invocations.
fn derive_describe(input: TokenStream) -> TokenStream {
    // TODO (3): parse, expand, and turn any error into tokens with `into_compile_error`.
    todo!()
}

fn main() {
    println!("{}", derive_describe(quote! { struct P { x: u8 } }));
    println!("{}", derive_describe(quote! { enum E { A } }));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_compile_errors(tokens: &TokenStream) -> usize {
        tokens.to_string().matches("compile_error").count()
    }

    #[test]
    fn good_input() {
        let out = derive_describe(quote! { struct P { x: u8, #[describe(skip)] y: u8 } });
        assert_eq!(count_compile_errors(&out), 0);
        let expected: syn::ItemImpl = syn::parse_quote! {
            impl Describe for P { fn field_names() -> &'static [&'static str] { &["x"] } }
        };
        assert_eq!(syn::parse2::<syn::ItemImpl>(out).unwrap(), expected);
    }

    #[test]
    fn wrong_kind_of_item() {
        let e: DeriveInput = syn::parse_quote!(
            enum E {
                A,
            }
        );
        assert_eq!(expand(&e).unwrap_err().to_string(), ENUM_MSG);
        let u: DeriveInput = syn::parse_quote!(union U { a: u8 });
        assert_eq!(expand(&u).unwrap_err().to_string(), UNION_MSG);
        let t: DeriveInput = syn::parse_quote!(
            struct T(u8);
        );
        assert_eq!(expand(&t).unwrap_err().to_string(), UNNAMED_MSG);

        let out = derive_describe(quote! { enum E { A } });
        assert_eq!(count_compile_errors(&out), 1);
        assert!(out.to_string().contains(ENUM_MSG));
        // Not even an item: syn's own parse error is reported the same way.
        let out = derive_describe(quote! { fn f() {} });
        assert_eq!(count_compile_errors(&out), 1);
    }

    #[test]
    fn error_points_at_the_enum_keyword() {
        let src = "#[derive(Describe)]\npub enum E {\n    A,\n}";
        let input: DeriveInput = syn::parse_str(src).unwrap();
        let start = expand(&input).unwrap_err().span().start();
        // Line 2, after `pub ` (columns count from 0).
        assert_eq!((start.line, start.column), (2, 4));
    }

    #[test]
    fn all_bad_attributes_are_reported() {
        let out = derive_describe(quote! {
            struct S {
                #[describe(hide)] a: u8,
                #[describe(skip)] b: u8,
                #[describe(rename = "x")] c: u8,
            }
        });
        assert_eq!(count_compile_errors(&out), 2);
        assert_eq!(out.to_string().matches(ATTR_MSG).count(), 2);
    }
}
