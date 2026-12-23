# Functions that belong to a type: methods

`cost(&rome)` works, but it would be nicer to ask the trip itself: `rome.cost()`. Put the function
in an `impl` block (for *implementation*):

```rust
struct Trip {
    days: i32,
    cents_per_day: i32,
}

impl Trip {
    fn cost(&self) -> i32 {
        self.days * self.cents_per_day
    }

    fn extend(&mut self, days: i32) {
        self.days += days;
    }

    fn into_bill(self) -> String {
        format!("{} days: {}", self.days, self.cost())
    } // self ends here
}

fn main() {
    let mut rome = Trip { days: 3, cents_per_day: 9000 };
    rome.extend(2);
    println!("{}", rome.cost()); // 45000
    println!("{}", rome.into_bill()); // 5 days: 45000
}
```

`self` is the value before the dot. It comes in the three forms you know from chapter 4:

- `&self`: only look. Most methods.
- `&mut self`: change it.
- `self`: take it. After `rome.into_bill()`, `rome` is gone.

In the call you just write a dot. Rust puts in the `&` or `&mut` for you.

This is what `text.len()`, `text.push_str("...")` and the others were all along.

> **Curious?** In Python, fields and methods are both inside `class`. Rust keeps them apart:
> `struct` says what it *is*, `impl` what it can *do*. That pays off in chapter 10, where you'll
> add abilities to types that somebody else wrote.

> **In C** there are only functions, so you write `trip_cost(&rome)`, with the name of the type in
> front.
