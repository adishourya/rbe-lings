If several things can go wrong, you make a type of your own for them. Usually an enum: it's *this*
or *that*.

<!-- page -->

### When to use it

- **In a library**: yes, an enum. Your users want to tell "file missing" from "wrong password" and
  act on it.
- **In a program**: often `Box<dyn Error>` is enough (next page), because you only show the message.
  Many people use the crate `anyhow` for this, and `thiserror` to write the enum with less typing.

### In C, and why Rust differs

`errno` is a number: 2 means "no such file". Which file? It can't tell you. An enum case can carry
that along: `NotFound { path: String }`. And with `match` the compiler makes sure you've considered
every kind.
