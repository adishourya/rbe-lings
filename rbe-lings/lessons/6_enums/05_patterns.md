# What a pattern can say

The left side in a `match` is a *pattern*. It can do much more than name a variant:

```rust
fn describe(cents: i32) {
    let text = match cents {
        0 => "free",
        1..=499 => "small change", // a range
        500 | 1000 | 2000 => "exactly a note", // one of these
        n if n < 0 => "you get money back", // with a condition
        _ => "a real price", // everything else
    };
    println!("{text}");
}

fn main() {
    describe(0); // free
    describe(1000); // exactly a note
    describe(-5); // you get money back
}
```

You can look into several values at once, and into structs:

```rust
struct Expense {
    cents: i32,
    paid: bool,
}

fn advice(e: &Expense, rich: bool) -> String {
    match (e, rich) {
        // `..` means: the other fields don't matter
        (Expense { paid: true, .. }, _) => String::from("done"),
        (Expense { cents, .. }, false) => format!("save {cents} first"),
        (_, true) => String::from("just pay"),
    }
}

fn main() {
    println!("{}", advice(&Expense { cents: 900, paid: false }, false));
}
```

The compiler checks that nothing is left out, for ranges too. If you forget the numbers from 3 to
7, it says so: `patterns 3_i32..=7_i32 not covered`.

> **Footgun** One in Rust itself: `_ =>` also swallows variants that you add later. For your own
> enums, list them all if you can. Then the compiler tells you about new ones.

> **In C** `switch` only compares whole numbers with fixed values. No texts, no ranges in the
> standard, and no looking inside anything. So C programs have long chains of `if` instead.
