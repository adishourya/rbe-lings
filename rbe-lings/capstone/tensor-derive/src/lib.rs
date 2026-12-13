//! rbe-tensor-derive: `#[derive(Dims)]` for structs whose fields name tensor dimensions.
//!
//! ```ignore
//! #[derive(Dims)]
//! struct Image {
//!     channels: usize,
//!     #[dims(name = "h")]
//!     height: usize,
//!     width: usize,
//!     #[dims(skip)]
//!     label: String,
//! }
//! ```
//!
//! expands to
//!
//! ```ignore
//! impl Image {
//!     pub const NAMES: [&'static str; 3] = ["channels", "h", "width"];
//!     pub fn shape(&self) -> [usize; 3] { [self.channels, self.height, self.width] }
//! }
//! impl ::rbe_tensor::Dims for Image {
//!     const NAMES: &'static [&'static str] = &["channels", "h", "width"];
//!     fn dims(&self) -> ::std::vec::Vec<usize> { ::std::vec![self.channels, self.height, self.width] }
//! }
//! ```
// Until `expand` calls `dim_fields`, the parsing code is unused; delete this `allow` once you're done.
#![allow(dead_code, unused_imports, unused_variables)]
use proc_macro::TokenStream;
use proc_macro2::{Literal, TokenStream as TokenStream2};
use quote::quote;
use syn::{Data, DeriveInput, Fields, Ident, LitStr, Type, parse_macro_input};

/// The entry point the compiler calls with the tokens of the struct. Given.
///
/// `attributes(dims)` registers `#[dims(...)]` as an inert helper attribute, so the compiler
/// accepts it on fields of a struct that derives `Dims`.
#[proc_macro_derive(Dims, attributes(dims))]
pub fn derive_dims(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// One dimension: the field it reads and the name it reports.
struct Dim {
    field: Ident,
    name: String,
}

/// The dimensions of a struct, in field order.
///
/// - Only structs with named fields are accepted; anything else is an error spanning the type's
///   name ("#[derive(Dims)] needs a struct with named fields").
/// - A field marked `#[dims(skip)]` is left out, whatever its type.
/// - `#[dims(name = "h")]` reports the dimension as `"h"` instead of the field's name.
/// - Any other field must have type `usize`; otherwise it's an error spanning the field's type.
/// - Unknown keys inside `#[dims(...)]` are an error spanning the key.
fn dim_fields(input: &DeriveInput) -> syn::Result<Vec<Dim>> {
    // TODO: match `input.data` for `Data::Struct` with `Fields::Named`; for anything else return
    //       `Err(not_named(input))`. For each field: look through `field.attrs` for `dims` attributes and
    //       read them with `attr.parse_nested_meta` (`skip`, and `name = "..."` via
    //       `meta.value()?.parse::<LitStr>()?`; anything else: `Err(meta.error(...))`). Skip the field
    //       if asked; otherwise check `is_usize(&field.ty)` (error: `syn::Error::new_spanned(&field.ty, ...)`)
    //       and push a `Dim`.
    todo!()
}

fn not_named(input: &DeriveInput) -> syn::Error {
    syn::Error::new_spanned(
        &input.ident,
        "#[derive(Dims)] needs a struct with named fields",
    )
}

/// True if `ty` is written as plain `usize`. Given. (A macro sees tokens, not types: a type
/// alias for `usize` would not be recognised.)
fn is_usize(ty: &Type) -> bool {
    matches!(ty, Type::Path(p) if p.qself.is_none() && p.path.is_ident("usize"))
}

/// The generated code: the inherent `NAMES` and `shape` (with the exact length in their types)
/// and the `::rbe_tensor::Dims` impl. Generic structs work: the impls carry the struct's
/// generics and where-clause.
fn expand(input: &DeriveInput) -> syn::Result<TokenStream2> {
    let ty = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    // TODO: this placeholder compiles but describes no dimensions at all. Replace it:
    //       1. call `dim_fields(input)?`;
    //       2. collect the field idents and the names into two `Vec`s, and make the length a
    //          literal with `Literal::usize_unsuffixed(dims.len())`;
    //       3. in `quote!`, repeat them with `#(#names),*` and `#(self.#fields),*`.
    Ok(quote! {
        impl #impl_generics #ty #ty_generics #where_clause {
            /// The dimension names, in axis order.
            pub const NAMES: [&'static str; 0] = [];

            /// The dimension sizes, in axis order.
            pub fn shape(&self) -> [usize; 0] {
                []
            }
        }

        impl #impl_generics ::rbe_tensor::Dims for #ty #ty_generics #where_clause {
            const NAMES: &'static [&'static str] = &[];

            fn dims(&self) -> ::std::vec::Vec<usize> {
                ::std::vec::Vec::new()
            }
        }
    })
}
