// GOAL
//   Practise a `Builder` derive: generating a second struct and its methods from a struct's
//   fields, treating `Option<T>` fields differently by inspecting their syntax, and absolute paths
//   in generated code.
//
//   The expected expansion is spelled out in full in the `expansion` test. The builder struct and
//   `builder()` are done; fill in the three TODOs.
//
// DO
//   1. Write the body of `option_inner`: match `Type::Path`, take the last path segment, and check
//      that its ident is `Option` and that it has exactly one angle-bracketed generic argument
//      which is a type. Return that type, and otherwise `None`.
//   2. In `setters`, generate one setter per field:
//      `pub fn <field>(mut self, value: <T>) -> Self`. It stores
//      `::std::option::Option::Some(value)` and returns `self`. For an `Option<T>` field the
//      setter takes `T`.
//   3. In `build_fields`, generate one `field: expr` per field. Required fields:
//      `self.<field>.ok_or("missing field `<field>`")?` (build the message with `format!` and
//      interpolate the string). `Option` fields: just `self.<field>`.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS
//   The code that `derive_builder` generates, on one line. The `expansion` test shows what it
//   should be.
//
// `rbe` also runs the tests at the bottom of this file.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, GenericArgument, PathArguments, Type};

// `Some(T)` if `ty` is spelled `Option<T>`. A macro only sees tokens, not types: it can't tell
// that `std::option::Option<T>` or a type alias mean the same thing. Checking the last path
// segment is the usual compromise (it also accepts `std::option::Option<T>`).
fn option_inner(ty: &Type) -> Option<&Type> {
    // TODO (1): match `Type::Path`, take the LAST path segment, check its ident is `Option`
    // and that it has exactly one angle-bracketed generic argument which is a type.
    todo!()
}

// The body of `#[proc_macro_derive(Builder)]`, for structs with named fields.
fn derive_builder(input: TokenStream) -> TokenStream {
    let input: DeriveInput = syn::parse2(input).expect("not an item");
    let name = &input.ident;
    let builder = format_ident!("{name}Builder");
    let Data::Struct(data) = &input.data else {
        panic!("Builder only works on structs")
    };
    let Fields::Named(fields) = &data.fields else {
        panic!("Builder needs named fields")
    };
    let fields: Vec<_> = fields.named.iter().collect();
    let idents: Vec<_> = fields.iter().map(|f| f.ident.as_ref().unwrap()).collect();

    // Every builder field is an `Option`; an `Option<T>` field stays `Option<T>` (not
    // `Option<Option<T>>`), so "not set" simply means `None`.
    let builder_fields = fields.iter().map(|f| {
        let ident = &f.ident;
        let ty = &f.ty;
        if option_inner(ty).is_some() {
            quote! { #ident: #ty }
        } else {
            quote! { #ident: ::std::option::Option<#ty> }
        }
    });

    // A setter takes the inner type for optional fields, so callers write `.dir("x")`, not
    // `.dir(Some("x"))`.
    // TODO (2): one setter per field: `pub fn <field>(mut self, value: <T>) -> Self`, which
    // stores `::std::option::Option::Some(value)` and returns `self`. For an `Option<T>` field
    // the setter takes `T`.
    let setters = fields.iter().map(|_f| -> TokenStream { todo!() });

    // TODO (3): one `field: expr` per field for `build`. Required fields:
    // `self.<field>.ok_or("missing field `<field>`")?` (build the message with `format!` and
    // interpolate the string). `Option` fields: just `self.<field>`.
    let build_fields = fields.iter().map(|_f| -> TokenStream { todo!() });

    // Generated code uses absolute paths (`::std::option::Option`): the user's crate might
    // define its own `Option` or `Result`, and the macro's output is pasted into their scope.
    quote! {
        pub struct #builder {
            #(#builder_fields),*
        }

        impl #name {
            pub fn builder() -> #builder {
                #builder {
                    #(#idents: ::std::option::Option::None),*
                }
            }
        }

        impl #builder {
            #(#setters)*

            pub fn build(self) -> ::std::result::Result<#name, ::std::string::String> {
                ::std::result::Result::Ok(#name {
                    #(#build_fields),*
                })
            }
        }
    }
}

fn main() {
    let out = derive_builder(quote! {
        struct Command { executable: String, current_dir: Option<String> }
    });
    println!("{out}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    #[test]
    fn detects_option() {
        let t: Type = parse_quote!(Option<String>);
        assert_eq!(option_inner(&t), Some(&parse_quote!(String)));
        let t: Type = parse_quote!(std::option::Option<Vec<u8>>);
        assert_eq!(option_inner(&t), Some(&parse_quote!(Vec<u8>)));
        for not_option in [
            quote!(String),
            quote!(Vec<Option<u8>>),
            quote!(Option),
            quote!(&Option<u8>),
        ] {
            let t: Type = syn::parse2(not_option).unwrap();
            assert_eq!(option_inner(&t), None, "{}", quote!(#t));
        }
    }

    #[test]
    fn expansion() {
        let input = quote! {
            #[derive(Builder)]
            pub struct Command {
                executable: String,
                args: Vec<String>,
                current_dir: Option<String>,
            }
        };
        let expected: syn::File = parse_quote! {
            pub struct CommandBuilder {
                executable: ::std::option::Option<String>,
                args: ::std::option::Option<Vec<String>>,
                current_dir: Option<String>
            }

            impl Command {
                pub fn builder() -> CommandBuilder {
                    CommandBuilder {
                        executable: ::std::option::Option::None,
                        args: ::std::option::Option::None,
                        current_dir: ::std::option::Option::None
                    }
                }
            }

            impl CommandBuilder {
                pub fn executable(mut self, value: String) -> Self {
                    self.executable = ::std::option::Option::Some(value);
                    self
                }
                pub fn args(mut self, value: Vec<String>) -> Self {
                    self.args = ::std::option::Option::Some(value);
                    self
                }
                pub fn current_dir(mut self, value: String) -> Self {
                    self.current_dir = ::std::option::Option::Some(value);
                    self
                }

                pub fn build(self) -> ::std::result::Result<Command, ::std::string::String> {
                    ::std::result::Result::Ok(Command {
                        executable: self.executable.ok_or("missing field `executable`")?,
                        args: self.args.ok_or("missing field `args`")?,
                        current_dir: self.current_dir
                    })
                }
            }
        };
        let actual: syn::File = syn::parse2(derive_builder(input)).expect("invalid output");
        assert_eq!(actual, expected);
    }
}
