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
    let named = match &input.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(named) => named,
            _ => return Err(not_named(input)),
        },
        _ => return Err(not_named(input)),
    };
    let mut dims = Vec::new();
    for field in &named.named {
        let ident = field.ident.clone().expect("named fields have names");
        let mut name = ident.to_string();
        let mut skip = false;
        for attr in field.attrs.iter().filter(|a| a.path().is_ident("dims")) {
            // `parse_nested_meta` walks the comma-separated items in `#[dims(...)]`.
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("skip") {
                    skip = true;
                    Ok(())
                } else if meta.path.is_ident("name") {
                    name = meta.value()?.parse::<LitStr>()?.value();
                    Ok(())
                } else {
                    Err(meta.error("expected `skip` or `name = \"...\"`"))
                }
            })?;
        }
        if skip {
            continue;
        }
        if !is_usize(&field.ty) {
            // Spanning the type puts the red squiggle exactly where the mistake is.
            return Err(syn::Error::new_spanned(
                &field.ty,
                "a dimension must be `usize`; mark other fields #[dims(skip)]",
            ));
        }
        dims.push(Dim { field: ident, name });
    }
    Ok(dims)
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
    let dims = dim_fields(input)?;
    let ty = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    // Unsuffixed, so the array length reads `3`, not `3usize`, in error messages.
    let n = Literal::usize_unsuffixed(dims.len());
    let fields: Vec<&Ident> = dims.iter().map(|d| &d.field).collect();
    let names: Vec<&str> = dims.iter().map(|d| d.name.as_str()).collect();
    // Paths start with `::` so a user's own `mod std` or `Dims` can't hijack them.
    Ok(quote! {
        impl #impl_generics #ty #ty_generics #where_clause {
            /// The dimension names, in axis order.
            pub const NAMES: [&'static str; #n] = [#(#names),*];

            /// The dimension sizes, in axis order.
            pub fn shape(&self) -> [usize; #n] {
                [#(self.#fields),*]
            }
        }

        impl #impl_generics ::rbe_tensor::Dims for #ty #ty_generics #where_clause {
            const NAMES: &'static [&'static str] = &[#(#names),*];

            fn dims(&self) -> ::std::vec::Vec<usize> {
                ::std::vec![#(self.#fields),*]
            }
        }
    })
}
