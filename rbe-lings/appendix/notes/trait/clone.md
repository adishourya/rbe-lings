`Copy` happens by itself and is cheap. `Clone` you ask for, and it may be expensive. This page shows
both.

<!-- page -->

### When to use it

- `Copy` for small, simple values: coordinates, a colour, an enum without data.
- `Clone` for things with memory of their own.
- **While you're learning, `.clone()` to please the borrow checker is fine.** Go over it later:
  often a `&` is enough.

### In C, and why Rust differs

In C, `=` always copies the bytes of a struct, but for pointers only the address. A full copy
(`strdup`) is something you do yourself, and you have to remember which of the two you've got. In
Python it's `b = a` against `copy.deepcopy(a)`.

Rust separates them clearly. `=` never costs much: it copies a few bytes or moves. Whatever may take
time is visible in the code as `clone()`. The compiler also won't let you mark a type with a
`String` in it as `Copy`.
