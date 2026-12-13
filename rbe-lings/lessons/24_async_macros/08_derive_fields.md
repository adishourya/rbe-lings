# Derives that read fields and attributes

Most useful derives do something per field: serialize it, compare it, generate a setter for
it. And most let the user adjust that per field with a *helper attribute*, like
`#[serde(rename = "id")]`. This lesson covers both, using a `Builder` derive as the example.

## The goal

```rust,ignore
#[derive(Builder)]
pub struct Command {
    executable: String,
    args: Vec<String>,
    current_dir: Option<String>,
}

let cmd = Command::builder()
    .executable("cargo".into())
    .args(vec!["build".into()])
    .build()?; // Err("missing field `executable`") if it wasn't set
```

The derive must generate a `CommandBuilder` struct with every field wrapped in `Option`, a
`builder()` constructor, one setter per field, and a `build` that checks required fields.

## Iterating fields

```rust,ignore
let Data::Struct(data) = &input.data else { /* error */ };
let Fields::Named(fields) = &data.fields else { /* error */ };

let setters = fields.named.iter().map(|f| {
    let ident = &f.ident;    // Option<Ident>; `quote` prints nothing for `None`
    let ty = &f.ty;
    quote! {
        pub fn #ident(mut self, value: #ty) -> Self {
            self.#ident = ::std::option::Option::Some(value);
            self
        }
    }
});
quote! { impl #builder { #(#setters)* } }
```

Iterators of token streams interpolate directly in a repetition, so build the pieces with
`map` and assemble them at the end.

## Looking at types: syntax, not semantics

`Option<String>` fields should stay optional: the builder field should be `Option<String>`
(not `Option<Option<String>>`), the setter should take a `String`, and `build` should not
require it. So the macro has to recognise `Option<T>` and get at `T`:

```rust,ignore
fn option_inner(ty: &Type) -> Option<&Type> {
    let Type::Path(p) = ty else { return None };
    let last = p.path.segments.last()?;                 // `Option` in `std::option::Option`
    if last.ident != "Option" { return None; }
    let PathArguments::AngleBracketed(args) = &last.arguments else { return None };
    match args.args.first()? {
        GenericArgument::Type(inner) => Some(inner),
        _ => None,
    }
}
```

The important limitation: **a macro sees tokens, not types.** It runs before type checking, so
it can't know that `type MaybeName = Option<String>;` is an option, or that the user's own
`struct Option<T>` is not the std one. Every derive in the ecosystem makes the same syntactic
guess and offers an attribute to override it when it guesses wrong.

## Hygiene: write paths that can't be hijacked

The generated code is pasted into the user's module, where `Option`, `Result` or `String` might
mean something else. Proc-macro output is *unhygienic* for items like these (unlike
`macro_rules!` locals), so generated code spells paths absolutely: `::std::option::Option`,
`::core::result::Result`, `::std::string::String`. For your own runtime crate, the convention
is `::my_crate::Trait`.

## Helper attributes

A derive declares which attributes it owns:

```rust,ignore
#[proc_macro_derive(Describe, attributes(describe))]
```

Then `#[describe(...)]` is allowed on the item and its fields, and is passed to the macro in
`attrs`. Other attributes on the same field (`#[serde(...)]`, doc comments, which are
`#[doc = "..."]`) also show up there and belong to other macros: skip them, never reject them.

syn parses the common `name(key, key = value, nested(...))` shape with `parse_nested_meta`:

```rust,ignore
for attr in &field.attrs {
    if !attr.path().is_ident("describe") {
        continue;
    }
    attr.parse_nested_meta(|meta| {
        if meta.path.is_ident("skip") {
            skip = true;                              // #[describe(skip)]
            Ok(())
        } else if meta.path.is_ident("rename") {
            let lit: syn::LitStr = meta.value()?.parse()?; // #[describe(rename = "id")]
            rename = Some(lit.value());
            Ok(())
        } else {
            Err(meta.error("unknown describe option"))
        }
    })?;
}
```

`meta.value()` consumes the `=` and returns a parser for what follows; `.parse()` reads any
syn type from it (a `LitStr`, a `LitInt`, an `Expr`, a `Type`...). The closure is called once
per comma-separated entry. Returning `Err` stops parsing, and the error points at that entry.

## Returning `syn::Result`

Once parsing attributes can fail, the expansion function should return
`syn::Result<TokenStream>` and use `?` everywhere, instead of panicking. How that error reaches
the user is the subject of the next lesson.

## See also

- [`syn::Field`](https://docs.rs/syn/latest/syn/struct.Field.html),
  [`syn::Type`](https://docs.rs/syn/latest/syn/enum.Type.html) and
  [`syn::Path`](https://docs.rs/syn/latest/syn/struct.Path.html)
- [`Attribute::parse_nested_meta`](https://docs.rs/syn/latest/syn/struct.Attribute.html#method.parse_nested_meta)
- [The Reference: derive macro helper attributes](https://doc.rust-lang.org/reference/procedural-macros.html#derive-macro-helper-attributes)
- [The proc-macro workshop's `builder` project](https://github.com/dtolnay/proc-macro-workshop#derive-macro-derivebuilder),
  a longer version of the first exercise
