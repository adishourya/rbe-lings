# Turning one thing into another: `From`

`String::from("Tea")` is a trait too: `From<&str>`, "can be made from a `&str`". Do the same for
your types:

```rust
#[derive(Debug, PartialEq)]
struct Cents(i32);

impl From<i32> for Cents {
    fn from(n: i32) -> Self {
        Cents(n)
    }
}

fn print_price(price: impl Into<Cents>) {
    println!("{:?}", price.into());
}

fn main() {
    let a = Cents::from(350);
    let b: Cents = 350.into(); // the same, from the other side
    println!("{}", a == b);
    print_price(405);
}
```

If you write `From`, you get `into()` for free. It turns into whatever type is expected at that
place.

`From` is for conversions that **always work**. If it can fail, there's `TryFrom`, which gives a
`Result`. (`try_into` from chapter 8 is its other side.)

And for text there's `FromStr`, the trait behind `parse`:

```rust
use std::str::FromStr;

#[derive(Debug)]
struct Cents(i32);

impl FromStr for Cents {
    type Err = String; // which error this one gives

    fn from_str(text: &str) -> Result<Self, String> {
        let Some((euros, cents)) = text.split_once('.') else {
            return Err(format!("no point in {text}"));
        };
        match (euros.parse::<i32>(), cents.parse::<i32>()) {
            (Ok(e), Ok(c)) if cents.len() == 2 => Ok(Cents(e * 100 + c)),
            _ => Err(format!("not an amount: {text}")),
        }
    }
}

fn main() {
    println!("{:?}", "12.05".parse::<Cents>()); // Ok(Cents(1205))
    println!("{:?}", "12.5".parse::<Cents>()); // Err(...)
}
```

`type Err = String;` fills in a type that the trait left open. Traits can leave types open as well
as methods.

> **Curious?** Does `?` have something to do with this? Yes! If the error isn't of the type your
> function gives back, `?` calls `From` to convert it. More about that in chapter 14.
