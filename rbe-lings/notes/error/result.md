`Result` is `Option` with a reason: `Ok(value)` or `Err(what went wrong)`.

<!-- page -->

### When to use it

For anything that can fail for a reason the caller might care about: files, networks, reading input.
If there's only one obvious reason ("not found in the list"), `Option` is enough.

### In C, and why Rust differs

A C function has one return value, and has to use it for both the answer and the error. `read()`
returns the number of bytes, or -1. Use that -1 as a length by mistake, and it becomes a gigantic
number.

A `Result` is either one or the other, never both, and you have to look which. It's just an enum
from chapter 02, with no special support from the processor or the operating system. That's why
`map`, `and_then` and `match` work on it as on any other value.
