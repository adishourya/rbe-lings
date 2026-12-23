# Leaving early

`return` gives a value back right away and skips the rest of the function. Use it for the special
cases at the top, so the normal case stays simple:

```rust
fn price_each(cents: i32, people: i32) -> i32 {
    if people == 0 {
        return 0;
    }
    cents / people
}

fn main() {
    println!("{} {}", price_each(900, 3), price_each(900, 0)); // 300 0
}
```

It also stops a search as soon as you've found something:

```rust
fn first_over(week: [i32; 7], limit: i32) -> i32 {
    for cents in week {
        if cents > limit {
            return cents;
        }
    }
    0
}

fn main() {
    println!("{}", first_over([350, 0, 1200, 480, 2350, 999, 0], 500)); // 1200
}
```

At the end of a function, leave `return` out. That's only a habit among Rust programmers, but every
Rust program you read follows it.

> **Curious?** Is giving back 0 for "nothing found" a good idea? No! Somebody may really have spent
> 0. C does it like this, or with -1, and forgetting to check for the special value has caused
> countless bugs. Python gives back `None`, and that's easy to forget too. Rust has something
> better, `Option`, and it's the reward in chapter 6.
