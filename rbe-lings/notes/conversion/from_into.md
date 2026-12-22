"Make a `String` from this `&str`", "make a price from this number": conversions are everywhere.
Rust gives them one common name. You write `From`, and `into()` comes for free.

<!-- page -->

### When to use it

- **Implement `From`**, never `Into`; you get the second one automatically.
- Only for conversions that **always succeed** and lose nothing. If it can fail, use `TryFrom` (the
  next page).
- **`impl Into<String>` as a parameter** lets callers pass a `&str` or a `String`.

### In C

You write functions like `struct Money money_from_cents(long cents)`, and every library picks its
own names. C also converts by itself where you may not want it: any pointer to `void *`, `double` to
`int`.

### Why Rust does it this way

Because it's a trait, other code can rely on it. The best example is `?` (chapter 15): when a
function returns an error of another type, `?` calls `From` to convert it. You write the conversion
once, and it is used on every line with a `?`.

Yet it's never fully hidden. In C++, a constructor can convert a value without a trace in the
calling code. In Rust you always see something: `into()`, `from()` or `?`.
