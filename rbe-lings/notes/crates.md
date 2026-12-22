A *crate* is what the compiler builds in one go: a program or a library. A module is a box inside
it.

<!-- page -->

### In C, and why Rust differs

C compiles each `.c` file separately and ties the results together with a *linker*. The linker knows
only names, not types. If a header is out of date, everything links, and the program goes wrong at
run time.

Rust compiles the whole crate as one, so types are always checked, across files too. The price is
time: a small change can mean more work for the compiler. That's one reason big projects are split
into several crates.
