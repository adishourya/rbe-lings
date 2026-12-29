Usually a function only needs to *look* at something, not own it. Then you lend it, with `&`. When
the function is done, you still have it.

<!-- page -->

### When to use which

- `&T` as a parameter: the normal choice.
- `&mut T`: if the function should change your value.
- `T`: if the function keeps it, for example to put it in a list.

In a *struct*, start with values it owns (`String`, not `&str`). References in structs need
lifetimes, and make everything more difficult.

### In C, and why Rust differs

A reference is a pointer: just an address, just as fast. But a C pointer may be NULL, may point to
something that has been freed, or may point just past the end of an array. For each pointer you have
to *know* that it's all right.

A Rust reference is always valid. That isn't checked while running, which would cost time. The
compiler proves it beforehand, and won't build the program if it can't.

Python also passes everything by reference, so there it works like this automatically. But any
function may then change your list without saying so. In Rust you see it at the call: `sort(&mut
names)`.
