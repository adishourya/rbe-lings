Some code is only for Windows, or only for tests. With `cfg` you leave parts out while compiling.

<!-- page -->

### When to use which

- `#[cfg(...)]` *removes* the code when the condition is false. Needed when it wouldn't even
  compile, such as a function that exists only on Windows.
- `if cfg!(...)` is an ordinary `if` with a fixed answer. Both branches must compile. Use it when
  possible, because then both are checked.

### In C, and why Rust differs

C uses `#ifdef`, which cuts text. It can cut through the middle of an expression, and a typo in the
name (`#ifdef WINDWOS`) counts as "not defined", without a word. In Rust `cfg` belongs to a complete
item, such as a function or a field, and Cargo warns about names it doesn't know.
