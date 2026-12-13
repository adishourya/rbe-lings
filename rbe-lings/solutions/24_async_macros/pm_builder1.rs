use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, GenericArgument, PathArguments, Type};

// `Some(T)` if `ty` is spelled `Option<T>`. A macro only sees tokens, not types: it can't tell
// that `std::option::Option<T>` or a type alias mean the same thing. Checking the last path
// segment is the usual compromise (it also accepts `std::option::Option<T>`).
fn option_inner(ty: &Type) -> Option<&Type> {
    let Type::Path(path) = ty else { return None };
    let last = path.path.segments.last()?;
    if last.ident != "Option" {
        return None;
    }
    let PathArguments::AngleBracketed(args) = &last.arguments else {
        return None;
    };
    match args.args.first()? {
        GenericArgument::Type(inner) if args.args.len() == 1 => Some(inner),
        _ => None,
    }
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
    let setters = fields.iter().map(|f| {
        let ident = &f.ident;
        let ty = option_inner(&f.ty).unwrap_or(&f.ty);
        quote! {
            pub fn #ident(mut self, value: #ty) -> Self {
                self.#ident = ::std::option::Option::Some(value);
                self
            }
        }
    });

    // Required fields turn `None` into an error; optional ones are passed through.
    let build_fields = fields.iter().map(|f| {
        let ident = f.ident.as_ref().unwrap();
        if option_inner(&f.ty).is_some() {
            quote! { #ident: self.#ident }
        } else {
            let msg = format!("missing field `{ident}`");
            quote! { #ident: self.#ident.ok_or(#msg)? }
        }
    });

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
