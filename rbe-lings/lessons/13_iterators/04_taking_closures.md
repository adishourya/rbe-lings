# Functions that take a closure

You can write such functions yourself. What type does the parameter have? Each closure has its own
type without a name, so you use a trait:

```rust
fn repeat(times: i32, mut action: impl FnMut(i32)) {
    for i in 0..times {
        action(i);
    }
}

fn apply_twice(n: i32, change: impl Fn(i32) -> i32) -> i32 {
    change(change(n))
}

fn main() {
    let mut sum = 0;
    repeat(4, |i| sum += i);
    println!("{sum}"); // 6
    println!("{}", apply_twice(5, |n| n * 10)); // 500
}
```

There are three of them, just like `&self`, `&mut self` and `self`:

- `Fn`: only looks at what it holds. Can be called as often as you like.
- `FnMut`: changes something it holds.
- `FnOnce`: gives something away, so it can be called only once.

As a function that takes one, ask for as little as you can: `FnOnce` if you call it once, `FnMut`
if you call it several times. Then most closures fit. An ordinary function fits too:
`apply_twice(5, double)`.

You can also give one back. It has to take its things along, so it needs `move`:

```rust
fn vat_of(percent: i32) -> impl Fn(i32) -> i32 {
    move |net| net + net * percent / 100
}

fn main() {
    let (food, other) = (vat_of(9), vat_of(21));
    println!("{} {}", food(1000), other(1000)); // 1090 1210
}
```

Without `move`, the closure would only borrow `percent`, and that's gone when `vat_of` ends. The
compiler tells you exactly that.
