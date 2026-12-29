`a + b` is short for `a.add(b)`. If you implement the trait `Add`, `+` works with your type too.
Like `__add__` in Python.

<!-- page -->

### When to use it

If everyone understands at once what it means: adding vectors, amounts of money, durations. Don't
use it for jokes such as `file + text` to write something.

### In C, and why Rust differs

In C, operators work only on built-in types, so you write `vec_add(a, vec_mul(b, c))`. Its advantage
is that `+` is always cheap and never surprising. C++ allows you to redefine nearly everything, even
the comma.

Rust sits in between. Only a fixed list of operators can be used, each through a trait with a clear
meaning. You can't invent new ones, and `=` and `&&` always do what you expect.
