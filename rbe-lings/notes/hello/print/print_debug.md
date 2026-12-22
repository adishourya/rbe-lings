You made your own type and want to look inside it while debugging. Python prints something for every
object. Rust prints nothing for your types until you ask, and this page shows the one-line way to
ask.

<!-- page -->

### When to use it

Put `#[derive(Debug)]` on nearly every type you write. It costs nothing if you don't use it, and
`{:?}`, `assert_eq!` and `dbg!` all need it.

### In C

There's no equivalent. You write a `print_person(struct Person *p)` for every struct and update it
by hand whenever you add a field. When C runs, field names no longer exist.

### Why Rust does it this way

Why not make every type printable, as Python does? Two reasons. A type may hold a password or a key,
and printing that by accident is a real security problem, so the author decides. And Rust adds
nothing to your program that you didn't ask for. `derive` keeps both: you decide, and the compiler
writes the code.
