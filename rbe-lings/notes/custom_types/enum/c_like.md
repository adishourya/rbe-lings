If none of the cases carries data, a Rust enum is just what C has: names for whole numbers. You can
choose the numbers and convert to them with `as`.

<!-- page -->

### When to use it

Choose numbers yourself only if somebody outside your program depends on them: codes in a file
format, a network protocol, a hardware register. Otherwise leave them out and let the compiler
number the cases.

### In C

```c
enum Color { RED = 1, GREEN = 2 };
enum Color c = 42;          // no such colour, but it compiles
```

A C enum is an integer that happens to have names.

### Why Rust does it this way

Rust lets you go from the enum to a number (`Color::Red as i32`), which always works. The other way
isn't allowed: `42 as Color` doesn't compile, because there might be no such colour. You write a
`match` that says what to do with an unknown number, or implement `TryFrom` (chapter 10).

So a `Color` you hold is *always* one of the listed ones. That is what allows `match` to do without
a "none of the above".
