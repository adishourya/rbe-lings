Writing `Stage::Beginner` in full every time gets long. `use` lets you drop the prefix.

<!-- page -->

### When to use it

Inside one function with a big `match`, `use Stage::*;` keeps things short. For a whole file, keep
the prefix: `Stage::Beginner` tells the reader where the name comes from. `Some`, `None`, `Ok` and
`Err` are the exceptions, since everyone knows them.

### In C, and why Rust differs

In C, all enum names land in one big space. If two enums both have `RED`, the program doesn't
compile, so C programmers write `COLOR_RED` and `LIGHT_RED` by hand. In Rust the names live *inside*
the enum, like files in a folder, so `Color::Red` and `Light::Red` get along, and shortening them is
your choice.

### A trap

Forget the `use` and write `match stage { Beginner => ... }`, and `Beginner` becomes a *new
variable* that matches anything. The compiler warns about it. Take that warning seriously.
