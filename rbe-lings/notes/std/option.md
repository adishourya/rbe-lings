You've met `Option` already. This page shows its everyday use: a calculation that has no answer,
such as dividing by zero.

<!-- page -->

### When to use it

- A result that may be absent: `first()`, `find()`, `get()`.
- A struct field that isn't always there: `middle_name: Option<String>`.

Not as a sign that something *failed*, because then the caller will ask why, and `Result` can answer
that. And if several fields are `None` at the same time, there's probably an enum hiding in your
struct (see chapter 02).

### In C, and why Rust differs

C uses special values: `NULL`, `-1`, `EOF`. For a division there isn't even one left, because every
number could be an answer. So you need a second channel: `int divide(int a, int b, int *result)`.
`Option` works the same way for every type, and you can't confuse "nothing" with a real value.
