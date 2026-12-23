# Errors your program can react to

A text is fine if a person reads it. If the *program* should react, for example ask again after a
typing mistake but give up if the shop is closed, use an enum:

```rust
#[derive(Debug, PartialEq)]
enum OrderError {
    NotOnTheMenu(String),
    NotEnoughMoney { missing: i32 },
}

fn order(item: &str, money: i32) -> Result<i32, OrderError> {
    let price = match item {
        "tea" => 350,
        "cake" => 405,
        _ => return Err(OrderError::NotOnTheMenu(String::from(item))),
    };
    if money < price {
        return Err(OrderError::NotEnoughMoney { missing: price - money });
    }
    Ok(money - price)
}

fn main() {
    match order("tea", 300) {
        Ok(change) => println!("Here's your tea, and {change} back"),
        Err(OrderError::NotEnoughMoney { missing }) => println!("{missing} cents short"),
        Err(OrderError::NotOnTheMenu(item)) => println!("Sorry, no {item}"),
    }
}
```

(`PartialEq` in the `derive` lets you compare with `==`.)

- `Option`: there may be nothing, and it's clear why.
- `Result<T, String>`: a message for people. Good for small programs.
- `Result<T, YourEnum>`: the caller can tell the cases apart.

> **Curious?** What if a function can fail in two ways, with two error types, and you want to use
> `?` for both? Then one has to be turned into the other. That needs traits, so it's in chapter 14,
> in the page on error types.

## `main` can fail too

```rust
fn run() -> Result<(), String> {
    Err(String::from("no expenses file"))
}

fn main() {
    if let Err(message) = run() {
        println!("Error: {message}");
        // std::process::exit(1) here would tell the shell that it failed
    }
}
```

`()` in `Result<(), String>` means: if it works, there's nothing to give back. You may also write
`fn main() -> Result<(), String>` and use `?` in `main` itself. An error is then printed like
`{:?}` does.
