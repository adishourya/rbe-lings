# When it won't import

Everybody hits these four. Here is what each message means.

**"cannot find function `print_amount` in this scope"** or **"use of unresolved module"**

The name isn't known *here*. Is there a `mod` line for the file, in its parent? Then you need `use
crate::...` in this file. Look at the `help` lines: Rust often finds the function and writes the
`use` line for you.

**"function `euros` is private"**

You found it, but it has no `pub`. Add it, if the outside should really use it. If the message says
that a *module* is private, `pub` is missing one step earlier: `pub mod monthly;`.

**"file not found for module `money`"**

There's a `mod money;`, but no such file. The message says where Rust looked. Typical reasons: a
spelling mistake, the file is in the wrong folder, or `mod money;` is in a file other than its
parent.

**No error, but your new file seems to be ignored**

Then no `mod` line leads to it. You could even write nonsense in it and it would still compile.

## In short

- **One** `mod` line per file, in the parent: `main.rs`, or `report.rs` for the folder `report`.
- `pub` on everything that's used from outside.
- `use crate::...` in **each** file that wants the short name.
