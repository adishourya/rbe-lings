# Procedural macros: `#[derive(Dims)]`

Shapes like `[3, 32, 32]` are easy to get wrong: was it channels first or last? Milestone 6 lets
you name dimensions with a struct and have the compiler write the boilerplate:

```rust,ignore
use rbe_tensor::{Dims, Tensor};

#[derive(Dims)]
struct Image {
    channels: usize,
    height: usize,
    width: usize,
}

let img = Image { channels: 3, height: 32, width: 32 };
let t: Tensor<f32> = img.zeros();
assert_eq!(Image::NAMES, ["channels", "height", "width"]);
let per_row = t.sum_axis(Image::axis("width"), false);
```

## What a derive macro is

A *procedural macro* is a Rust function that runs **inside the compiler**: it receives the
tokens of an item and returns new tokens to add to the program. A derive macro receives the
struct or enum it's attached to and returns extra items (usually `impl` blocks) to put after it.

Because the compiler has to compile and load it before it can expand anything, a proc macro
lives in its own crate with

```toml
[lib]
proc-macro = true
```

and such a crate may export *only* macros. That's why there are two crates: `rbe-tensor-derive`
defines the macro, and `rbe-tensor` re-exports it next to the `Dims` trait it implements (macros
and traits live in different namespaces, so both can be called `Dims`, like `serde::Serialize`).

## syn and quote

Working on raw tokens would be miserable, so everyone uses two crates:

- [`syn`](https://docs.rs/syn) parses tokens into a syntax tree. `DeriveInput` is "the item a
  derive is attached to": its name, generics, attributes, and `data` (struct fields or enum
  variants).
- [`quote`](https://docs.rs/quote) turns Rust-looking templates back into tokens. `#name`
  inserts a variable; `#(#items),*` repeats over an iterator, comma-separated.

```rust,ignore
#[proc_macro_derive(Dims, attributes(dims))]
pub fn derive_dims(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(&input).unwrap_or_else(syn::Error::into_compile_error).into()
}

// inside expand, with `fields: Vec<&Ident>` and `names: Vec<&str>`:
quote! {
    impl #impl_generics ::rbe_tensor::Dims for #ty #ty_generics #where_clause {
        const NAMES: &'static [&'static str] = &[#(#names),*];
        fn dims(&self) -> ::std::vec::Vec<usize> { ::std::vec![#(self.#fields),*] }
    }
}
```

A `&str` inside `quote!` becomes a string literal; an `Ident` becomes an identifier. Generic
structs work thanks to `generics.split_for_impl()`, which gives the three pieces of
`impl<T: Bound> Trait for Name<T> where ...` in the right form.

## Helper attributes

`attributes(dims)` registers `#[dims(...)]` as an *inert helper attribute*: the compiler accepts
it on the struct's fields and leaves it for the macro to read. Ours understands `skip` and
`name = "..."`:

```rust,ignore
for attr in field.attrs.iter().filter(|a| a.path().is_ident("dims")) {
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
```

## Errors are compile errors

A proc macro must never panic on bad input (the user gets an unhelpful "proc-macro derive
panicked"). Return a `syn::Error` instead, created with `Error::new_spanned(tokens, message)`:
the span makes rustc point at exactly those tokens, e.g. the type of a field that isn't `usize`.
`into_compile_error()` turns it into a `compile_error!` invocation in the output.

## Hygiene: write absolute paths

The generated code is pasted into the *user's* module. If it says `Vec` or `Dims`, it means
whatever those names mean there, and the user may have their own `Dims` or no import at all.
Write `::std::vec::Vec`, `::std::vec!` and `::rbe_tensor::Dims`: the leading `::` starts from
the crate root, so nothing local can shadow them.

## Traps

- A macro sees **tokens, not types**: `type Len = usize;` then `len: Len` is not recognisable as
  `usize`. Checking `path.is_ident("usize")` is the best you can do, and that's fine.
- The test can't compile until your macro emits *something* valid, so the starting point emits a
  placeholder with zero dimensions. Replace it piece by piece.
- `quote!` repetitions consume iterators: collect into `Vec`s if you use them twice.
- To see what you generate, `eprintln!("{tokens}")` in the macro prints during compilation, or
  install `cargo-expand`.

## See also

- The Reference: [procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html)
- The Book: [macros](https://doc.rust-lang.org/book/ch20-05-macros.html)
- [`syn::DeriveInput`](https://docs.rs/syn/latest/syn/struct.DeriveInput.html), [`Attribute::parse_nested_meta`](https://docs.rs/syn/latest/syn/struct.Attribute.html#method.parse_nested_meta), [`quote!`](https://docs.rs/quote/latest/quote/macro.quote.html)
- [The proc-macro workshop](https://github.com/dtolnay/proc-macro-workshop) by David Tolnay
