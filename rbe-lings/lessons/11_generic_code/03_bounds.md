# Asking for more than one promise

Several bounds are joined with `+`. When it gets long, move them behind the function with `where`:

```rust
use std::collections::HashMap;
use std::fmt::{Debug, Display};
use std::hash::Hash;

fn announce<T: Display + PartialOrd>(a: T, b: T) {
    if a > b {
        println!("{a} beats {b}");
    } else {
        println!("{b} beats {a}, or it's a draw");
    }
}

fn count_all<T>(items: &[T]) -> HashMap<&T, usize>
where
    T: Eq + Hash + Debug,
{
    let mut counts = HashMap::new();
    for item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
}

fn main() {
    announce(3, 7);
    println!("{:?}", count_all(&["tea", "cake", "tea"]).get(&"tea"));
}
```

There are three ways to write "any type that keeps this promise":

- `fn show(x: &impl Display)`: the short one. Best for one parameter.
- `fn show<T: Display>(x: &T)`: if you need the name `T` again, for example because two parameters
  must have the *same* type.
- `where`: like the second, for long lists.

You can even give a trait to every type that has another one. The standard library does that for
`to_string`: everything with `Display` gets it. You'd write

```rust
use std::fmt::Display;

trait Shout {
    fn shout(&self) -> String;
}

impl<T: Display> Shout for T {
    fn shout(&self) -> String {
        format!("{self}!").to_uppercase()
    }
}

fn main() {
    println!("{} {}", "tea".shout(), 42.shout()); // TEA! 42!
}
```

> **Curious?** Does a bound ask for as much as possible, to be safe? The other way round: ask only
> for what you use. Each extra bound shuts out types that would have worked.
