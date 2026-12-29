`'static` is the longest lifetime there is: valid until the end of the program. You'll meet it in
two places that mean different things.

<!-- page -->

### The two meanings

- `&'static str`: a reference that's **always valid**. All text between quotes in your code is this,
  because it's part of the program file itself.
- `T: 'static`: the value **contains no references that could expire**. A `String` satisfies that,
  even though it's dropped later. It means "you may keep this for as long as you like".

You'll see the second one with `thread::spawn`: a thread can go on after your function has finished.

### A trap

The compiler sometimes suggests adding `'static`. That's rarely what you want. Usually the solution
is to pass an owned value, with `move` or `clone()`.

### In C

A string between quotes is always valid there too, and `static` in a function makes a variable that
stays. But a `char *` doesn't show whether it's such a text or one that will soon be freed.
