Everything is private unless you write `pub`. Private means: usable in this module and the modules
inside it.

<!-- page -->

### When to use which

- nothing: until somebody outside needs it.
- `pub(crate)`: for the rest of your own program, but not for users of your library.
- `pub`: for everybody. In a library, that's a promise: you can't change it later without breaking
  other people's code.

### In C and Python, and why Rust differs

In C it's the other way round: every function is visible everywhere unless you write `static`. In
Python an underscore (`_helper`) is a polite request.

Rust picks private as the default because opening something up later is easy, and closing it is
hard. For code with `unsafe` there's more to it: `Vec` can only guarantee that its length is right
because nobody outside can touch that field.
