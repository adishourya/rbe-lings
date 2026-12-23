# The toolbox

You don't have to learn these by heart. Know that they exist, and look here.

```rust
fn main() {
    let prices = [350, 405, 120, 480];

    // Questions
    println!("{}", prices.iter().any(|c| *c > 400)); // true: at least one
    println!("{}", prices.iter().all(|c| *c > 400)); // false: every one
    println!("{:?}", prices.iter().find(|c| **c > 400)); // Some(405): the first that fits
    println!("{:?}", prices.iter().position(|c| *c == 120)); // Some(2)
    println!("{:?} {:?}", prices.iter().max(), prices.iter().min()); // Some(480) Some(120)
    println!("{}", prices.iter().filter(|c| **c < 400).count()); // 2

    // Parts
    let middle: Vec<_> = prices.iter().skip(1).take(2).collect();
    println!("{middle:?}"); // [405, 120]
    for pair in prices.windows(2) {
        print!("{} ", pair[1] - pair[0]); // 55 -285 360
    }
    println!();

    // Two at once, and backwards
    let names = ["tea", "cake"];
    for (name, cents) in names.iter().zip(prices).rev() {
        println!("{name} {cents}"); // cake 405, then tea 350
    }

    // Anything else: start with a value, and fold each item in
    let text = names.iter().fold(String::new(), |all, name| all + name + ".");
    println!("{text}"); // tea.cake.
}
```

`filter_map` does both in one step: the closure gives an `Option`, and what's `None` drops out:

```rust
fn main() {
    let numbers: Vec<i32> = "7 x 9".split(' ').filter_map(|t| t.parse().ok()).collect();
    println!("{numbers:?}"); // [7, 9]
}
```

And `collect` can do more than lists:

```rust
use std::collections::HashMap;

fn main() {
    let prices: HashMap<&str, i32> = [("tea", 350), ("cake", 405)].into_iter().collect();
    println!("{:?}", prices.get("tea"));

    // Into a Result: all of them, or the first error
    let good: Result<Vec<i32>, _> = "1 2".split(' ').map(|t| t.parse::<i32>()).collect();
    let bad: Result<Vec<i32>, _> = "1 x".split(' ').map(|t| t.parse::<i32>()).collect();
    println!("{:?} {}", good, bad.is_err());
}
```

That last one replaces a whole function from chapter 8.

Lists have some methods with closures of their own: `list.retain(|x| *x != 0)` keeps what fits, in
place.

> **Footgun** A chain isn't better by itself. If you need three `mut` variables in a closure, a
> `for` is easier to read. Both are good Rust.
