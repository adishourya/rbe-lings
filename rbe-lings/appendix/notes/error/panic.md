`panic!` stops with a message. It's meant for "this can't happen, and if it does, the program is
wrong".

<!-- page -->

### When to use it

- When continuing would do more damage: the data contradicts itself.
- In tests and while trying things out.
- **Not** for wrong input, missing files or a lost connection. In a library, almost never: let the
  caller decide.

### In C, and why Rust differs

If you go past the end of an array in C, the program often just continues, with garbage. It crashes
much later in some other place, or not at all, and someone finds the security hole.

Rust would rather stop at once, at the spot where it goes wrong, with the line number. First it
cleans up everything (`Drop`), and a panic in one thread doesn't take the others down. That's
friendlier than C's `abort()`. You *can* catch a panic, but it isn't meant to be used like
`try`/`except`.
