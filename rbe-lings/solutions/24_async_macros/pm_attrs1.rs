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
    let mut opts = FieldOpts::default();
    for attr in &field.attrs {
        if !attr.path().is_ident("describe") {
            continue;
        }
        // `parse_nested_meta` walks a comma-separated list like `skip, rename = "x"`, calling us
        // once per entry with `meta.path` set to its name.
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("skip") {
                opts.skip = true;
                Ok(())
            } else if meta.path.is_ident("rename") {
                // `value()` consumes the `=`; then we parse what follows as a string literal.
                let lit: LitStr = meta.value()?.parse()?;
                opts.rename = Some(lit.value());
                Ok(())
            } else {
                // `meta.error` points the error at this entry's tokens.
                Err(meta.error("unknown describe option, expected `skip` or `rename`"))
            }
        })?;
    }
    Ok(opts)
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
    let mut names = Vec::new();
    for field in &fields.named {
        let opts = field_options(field)?;
        if opts.skip {
            continue;
        }
        names.push(
            opts.rename
                .unwrap_or_else(|| field.ident.as_ref().unwrap().to_string()),
        );
    }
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
