# `+` for your own type

Operators are traits as well. `a + b` calls the method `add` of the trait `Add`:

```rust
use std::ops::{Add, AddAssign};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Cents(i32);

impl Add for Cents {
    type Output = Cents;

    fn add(self, other: Cents) -> Cents {
        Cents(self.0 + other.0)
    }
}

impl AddAssign for Cents {
    fn add_assign(&mut self, other: Cents) {
        self.0 += other.0;
    }
}

fn main() {
    let mut total = Cents(350) + Cents(405);
    total += Cents(100);
    println!("{total:?}"); // Cents(855)
}
```

`type Output` says what comes out. It needn't be the same type: a date minus a date gives a number
of days.

Now `Cents` is as handy as an `i32`, but `Cents(350) + Days(3)` still doesn't compile.

Use this where everybody knows what the sign means: money, times, vectors in maths. `basket + tea`
to put something into a basket is a riddle for whoever reads it. Call that `add`.

> **In C** you can't do this, so you write `cents_add(a, b)`. C++ can, and there `cout << x` uses
> the sign for "shift the bits" to print. Rust's authors tied each operator to a trait with a clear
> name, to make you think about its meaning.
