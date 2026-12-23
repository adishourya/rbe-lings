# Shorter ways to open an `Option`

If only one case matters, `match` is long. `if let` means "if it fits this pattern":

```rust
fn main() {
    let voucher: Option<i32> = Some(500);

    if let Some(cents) = voucher {
        println!("minus {cents}");
    } else {
        println!("no voucher");
    }
}
```

`let ... else` is for the opposite: go on if it fits, otherwise leave. The variable stays
available, and the rest of the function isn't pushed to the right:

```rust
fn print_discount(voucher: Option<i32>) {
    let Some(cents) = voucher else {
        println!("no voucher");
        return;
    };
    println!("minus {cents}");
}

fn main() {
    print_discount(Some(500));
    print_discount(None);
}
```

And a few methods, for the most common wishes:

```rust
fn main() {
    let voucher: Option<i32> = None;
    println!("{}", voucher.unwrap_or(0)); // the value, or else 0
    println!("{} {}", voucher.is_some(), voucher.is_none()); // false true
}
```

> **Footgun** There's also `voucher.unwrap()`: the value, and if it's `None`, the program stops.
> You'll see it in many examples because it's short. In your own programs, use it only where you
> can say why there's always a value.

> **Curious?** That looks a lot like the crash in C. The difference is that you *asked* for it,
> visibly, and that it always stops cleanly at that line. In C the same mistake may also carry on
> with garbage.
