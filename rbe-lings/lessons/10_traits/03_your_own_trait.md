# Your own promise

A shop sells drinks and gift boxes. Both have a price, worked out in different ways. The bill only
wants to know the price. So make that a trait:

```rust
trait Priced {
    fn cents(&self) -> i32;

    fn is_free(&self) -> bool {
        self.cents() == 0 // a default: types get this one for free
    }
}

struct Drink {
    large: bool,
}

struct GiftBox {
    items: Vec<i32>,
}

impl Priced for Drink {
    fn cents(&self) -> i32 {
        if self.large { 400 } else { 300 }
    }
}

impl Priced for GiftBox {
    fn cents(&self) -> i32 {
        let mut sum = 150; // the box itself
        for cents in &self.items {
            sum += cents;
        }
        sum
    }
}

fn print_price(thing: &impl Priced) {
    println!("{} free: {}", thing.cents(), thing.is_free());
}

fn main() {
    print_price(&Drink { large: true });
    print_price(&GiftBox { items: vec![350, 405] });
}
```

- `trait` lists what a type must be able to do. A method with a body is a *default*.
- `impl Priced for Drink` keeps the promise. If you leave out `cents`, it doesn't compile.
- `&impl Priced` as a parameter means "any type that's `Priced`".

You can give your trait to types that somebody else made, numbers included:
`impl Priced for i32 { ... }`. Python calls this idea *duck typing*: if it has a method `cents`,
it'll do. There you find out at run time that it doesn't. Rust checks it before.

> **Curious?** Where's inheritance, as in `class Tea(Drink)`? Rust doesn't have it. A type can keep
> many promises, but it doesn't take over the fields and habits of a parent. In large programs,
> deep family trees turned out to be hard to change, because one change at the top affects
> everything below.

> **Footgun** One rule surprises people: you may implement a trait for a type only if at least one
> of the two is yours. So `Display` for `Vec` isn't allowed. Otherwise two crates could each do it
> in their own way, and what then? The way out is a struct around it, as `Receipt` had.
