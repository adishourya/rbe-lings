`Option` is an enum: `Some(value)` or `None`. It's what Rust has instead of `None` in Python and
`NULL` in C. `unwrap()` takes the value out, and panics if there isn't one.

<!-- page -->

### What to use instead of `unwrap`

| You want | Write |
| --- | --- |
| a fallback value | `x.unwrap_or(0)` |
| to pass on the `None` | `x?` |
| to do something only if it's there | `if let Some(v) = x` |
| to handle both cases | `match` |
| to say why it can't be `None` | `x.expect("list is never empty")` |

### In C, and why Rust differs

Any pointer in C can be NULL, and the type doesn't show it. Tony Hoare, who invented the null
reference in 1965, later called it his "billion-dollar mistake", because of all the crashes it has
caused.

In Rust a missing value has a *different type*. An `i32` is always a number; an `Option<i32>` you
must first open. So you only check where it's needed, and the compiler knows where that is.

It costs nothing extra for pointers. `Option<Box<T>>` is as big as `Box<T>`: the compiler uses
address zero for `None`. In memory it's the same as in C.
