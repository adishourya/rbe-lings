# Shorter names with `use`

Writing `money::` everywhere gets tiring. `use` makes a short name:

```rust
mod money {
    pub fn print_amount(cents: i32) {
        println!("{}.{:02}", cents / 100, cents % 100);
    }

    pub fn with_tip(cents: i32) -> i32 {
        cents + cents / 10
    }
}

use money::print_amount;

fn main() {
    print_amount(1205); // the short name
    print_amount(money::with_tip(1000)); // the long one still works
}
```

It's like `from money import print_amount` in Python. All its forms:

- `use money::{print_amount, with_tip};` for several names
- `use money::with_tip as tipped;` gives it another name
- `use money::*;` takes everything public. Handy, but a reader can't see where a name comes from.

`mod` and `use` are easy to mix up. **`mod` says a file is part of the program**, once in the whole
program. **`use` only makes a shorter name**, in every file where you want it.

## The standard library

Rust brings its own modules, all inside `std`:

```rust
use std::cmp::max;
use std::f64::consts::PI;

fn main() {
    println!("{}", max(350, 420)); // 420
    println!("{:.2}", PI); // 3.14
}
```

No `mod` for those: `std` is always there. A few names that nearly every program needs come without
`use` too.

> **Curious?** Where do I find what's in `std`? On https://doc.rust-lang.org/std, with a search
> box. Don't read it from front to back. This course shows you the parts you'll use.
