An enum is a type whose value is **exactly one of a few possibilities**. You already know one:
`bool` is either `true` or `false`. An enum is a `bool` with as many cases as you like, with names
you choose.

The Rust addition is that each case can carry its own data. In the example below, a key press comes
with the key and a click with a position, while a page load comes with nothing.

<!-- page -->

### When to use it

Whenever something is "one of these":

- a state: `Connecting`, `Connected`, `Failed(String)`;
- a choice: `Card { number: String }`, `Cash`, `Invoice`;
- a message or a command: `Move { x: i32, y: i32 }`, `Quit`.

**Not** when the list is open-ended or changes while the program runs, such as the countries your
customers live in. That's data: a `String` or a database table. And not when both things can be true
at once: "wants a newsletter" and "is an adult" are two `bool`s in a struct.

### What you'd do in Python

Often a string, `status = "shipped"`, where the typo `"shiped"` is only found when it goes wrong. Or
one class per case, with a chain of `isinstance`. Python's own `Enum` gives you the names, but no
separate data for each case.

### In C

A C `enum` is a set of names for integers. To attach data you build it yourself, from a *tag* and a
`union`:

```c
enum Kind { KEY_PRESS, CLICK };
struct Event {
    enum Kind kind;                     // which case is it?
    union {                             // memory shared by all the cases
        char key;
        struct { long x, y; } click;
    } data;
};

long click_x(struct Event e) {
    return e.data.click.x;              // compiles, even if it was a key press
}
```

This is called a *tagged union*, and C programs are full of them. But nothing connects `kind` to
`data`. Forget to check the tag, and you read a letter as if it were a position.

### Why Rust does it this way

A Rust enum *is* that tagged union, with the tag looked after by the compiler. It's laid out in
memory in much the same way: a tag plus room for the largest case. What you gain:

- **You can only reach the data by asking which case it is**, with `match` or `if let`. The bug
  above can't be written.
- **`match` must cover every case.** Add a `Scroll` event next month, and the compiler lists every
  `match` that doesn't handle it yet. In C, a `switch` without that case just does nothing.

The idea is older than Rust: languages such as ML and Haskell have had it for decades, and the first
Rust compiler was written in one of them, OCaml. Rust's authors brought it to a language as
low-level as C.

The two most important types in Rust are ordinary enums: `Option` (a value or nothing) and `Result`
(a value or an error). So this page is the base for much of what follows.
