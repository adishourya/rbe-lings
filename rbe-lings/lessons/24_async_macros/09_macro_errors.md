# Reporting errors from a macro

A macro is part of the compiler's user interface. When the input is wrong, the user should get
an error that looks like any other compiler error: a clear message, pointing at the exact
tokens that caused it. Panicking does not achieve that.

## Why not panic

If a proc macro panics, the compiler reports:

```text
error: proc-macro derive panicked
 --> src/main.rs:3:10
  |
3 | #[derive(Describe)]
  |          ^^^^^^^^
  = help: message: Describe needs named fields
```

The message survives, but it points at the derive, not at the problem, and the macro stops at
the first issue. Panics are fine for "this can't happen" bugs in the macro itself, not for
mistakes in the user's code.

## `compile_error!`

The trick is that a macro can't fail, but it can *generate code that fails*. The built-in
`compile_error!("message")` macro makes compilation fail with that message, at the span of its
tokens. So on error, a proc macro returns tokens like

```rust,ignore
::core::compile_error! { "Describe needs named fields" }
```

with the span of those tokens set to the place the user should look.

## `syn::Error`

syn builds this for you. A `syn::Error` is a message plus a span:

```rust,ignore
// span: one token or a whole node, here the struct's fields
Error::new_spanned(&data.fields, "Describe needs named fields")
// span: an explicit `Span`, for example an identifier's
Error::new(ident.span(), "names starting with `_` are reserved")
```

`new_spanned` takes anything that implements `ToTokens` and covers all of its tokens, so the
whole node gets underlined. syn's parsers already produce `syn::Error`s (a failed
`parse2::<DeriveInput>`, a `meta.error(...)` from `parse_nested_meta`), so one `Result` type
covers everything.

To turn an error into tokens, use `err.to_compile_error()` (or `into_compile_error`, which
consumes it). The standard shape of a macro entry point:

```rust,ignore
fn derive_describe(input: TokenStream) -> TokenStream {
    syn::parse2::<DeriveInput>(input)
        .and_then(|input| expand(&input))         // expand: fn(&DeriveInput) -> syn::Result<TokenStream>
        .unwrap_or_else(syn::Error::into_compile_error)
}
```

The user now sees:

```text
error: Describe can't be derived for enums: use it on a struct
 --> src/main.rs:4:5
  |
4 | pub enum Shape {
  |     ^^^^
```

## Several errors at once

Users appreciate getting every problem in one compile, not one per attempt. `Error::combine`
merges errors; `to_compile_error` then emits one `compile_error!` per message:

```rust,ignore
let mut errors: Option<syn::Error> = None;
for field in fields {
    if let Err(e) = check(field) {
        match &mut errors {
            Some(all) => all.combine(e),
            None => errors = Some(e),
        }
    }
}
if let Some(e) = errors {
    return Err(e);
}
```

Stop early only when going on makes no sense (an enum where a struct is needed); keep going
for independent problems such as bad attributes on different fields.

## Spans in tests

Inside a real proc macro, spans point into the user's source. In a unit test, tokens built
with `quote!` have no real location. Parsing from a string with `syn::parse_str` *does* record
lines and columns, if `proc-macro2`'s `span-locations` feature is enabled, so a test can check
that an error points where it should:

```rust,ignore
let input: DeriveInput = syn::parse_str("#[derive(Describe)]\npub enum E { A }")?;
let span = expand(&input).unwrap_err().span();
assert_eq!((span.start().line, span.start().column), (2, 4)); // the `enum` keyword
```

## Other tools

- `proc_macro_error2` and `manyhow` wrap this pattern in attributes.
- Stable Rust has no way yet for a proc macro to emit a *warning*; only errors.
- For errors in the generated code itself (a missing trait impl on a field type), use
  `quote_spanned!(field.ty.span()=> ...)`, so the compiler's own error points at the field
  instead of at the derive.

## See also

- [`syn::Error`](https://docs.rs/syn/latest/syn/struct.Error.html), including `combine` and
  `to_compile_error`
- [`std::compile_error!`](https://doc.rust-lang.org/std/macro.compile_error.html)
- [`quote::quote_spanned!`](https://docs.rs/quote/latest/quote/macro.quote_spanned.html)
- [The Reference: procedural macros and errors](https://doc.rust-lang.org/reference/procedural-macros.html#procedural-macros-and-errors)
