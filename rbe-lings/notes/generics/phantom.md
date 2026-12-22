A type can have a parameter that doesn't appear in its data. It's there only for the compiler, as a
label. `PhantomData` is the field that says so.

<!-- page -->

### When to use it

Rarely, and you can safely skip it on a first reading. Two real uses:

- **Labels.** `Length<Metres>` and `Length<Feet>`: both only a number, but you can't add them
  together. That's on the next page.
- **Raw pointers.** If you build your own `Vec` (chapter 22), it tells the compiler that you own the
  elements behind the pointer.

### Why Rust does it this way

Why not simply allow an unused parameter? Because the compiler needs to know how the type *relates*
to `T`: does it own one, borrow one, or neither? Normally it sees that from the fields. If there's
no such field, you have to say it. In memory it takes no space at all.
