The number 5 can be five years or five days. If you wrap it in a struct of its own, the compiler can
tell them apart.

<!-- page -->

### When to use it

- For values with the same basic type that must not be mixed up: a customer number and an order
  number, euros and dollars.
- For a value that has been checked: an `Email` that you can only make through a function that
  checks it.
- To implement somebody else's trait for somebody else's type. Rust forbids that directly, but
  `struct Mine(Theirs)` is yours.

### In C, and why Rust differs

`typedef int years;` looks similar, but only makes a second name. You can still add years to days.
(Rust's `type Years = i64;` does exactly the same, so it doesn't help here either.) A C struct with
one field would work, but hardly anyone does it.

In 1999, NASA lost a Mars probe because one program supplied pound-force and the other expected
newtons. The wrapper costs nothing while running: in memory `Years(5)` is just a 5.
