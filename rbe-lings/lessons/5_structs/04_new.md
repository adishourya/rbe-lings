# Making one: `new`

A function in an `impl` without `self` belongs to the type, not to one value. You call it with
`::`:

```rust
#[derive(Debug)]
struct Expense {
    name: String,
    cents: i32,
}

impl Expense {
    fn new(name: &str, cents: i32) -> Self {
        Self {
            name: String::from(name),
            cents,
        }
    }
}

fn main() {
    let tea = Expense::new("Tea", 350);
    println!("{tea:?}");
}
```

Inside `impl Expense`, `Self` with a capital means `Expense`. So `String::from` and `String::new`
were functions of the type `String`.

`new` isn't a special word, only the usual name. If there are several ways to make one, give them
names that tell the difference: `Expense::new`, `Expense::free("Water")`.

> **In C** you'd write `expense_init(&e, "Tea", 350)`, and nothing stops you from using `e` when
> you forgot to call it. In Rust there's no value before it's complete.
