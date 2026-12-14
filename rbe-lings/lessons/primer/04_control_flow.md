# Loops and `match`

**The quirk:** Rust's loops look familiar, but `range(n)` is `0..n`, there is a bare `loop`
that can hand back a value, and `match` replaces long `if`/`elif` chains.

## `for` and ranges

```python
for i in range(5):        # 0..4
    print(i)
for i in range(1, 6):     # 1..5
    print(i)
for i in range(10, 0, -2):
    print(i)
```

```rust
fn main() {
    for i in 0..5 { println!("{i}"); } // 0..4, end excluded
    for i in 1..=5 { println!("{i}"); } // 1..5, `..=` includes the end
    for i in (2..=10).rev().step_by(2) { println!("{i}"); } // 10 8 6 4 2
}
```

## Looping over a list, with or without the index

```python
names = ["ann", "bo"]
for name in names:
    print(name)
for i, name in enumerate(names):
    print(i, name)
```

```rust
fn main() {
    let names = vec!["ann", "bo"];
    for name in &names { println!("{name}"); }
    for (i, name) in names.iter().enumerate() { println!("{i} {name}"); }
}
```

Note the `&` in `for name in &names`: it loops over the list *without consuming it*, so you can
still use `names` afterwards. (Why that matters is the ownership lesson.)

## `while` and `loop`

`while` is the same as Python's. `loop` is `while True`, and `break` can carry a value out:

```rust
fn main() {
    let mut n = 27;
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    println!("{steps} steps");

    let mut x = 1;
    let first_big = loop {
        x *= 3;
        if x > 100 { break x; } // the loop's value
    };
    println!("{first_big}"); // 243
}
```

## `match` instead of `if`/`elif`

```python
match code:
    case 200: msg = "ok"
    case 404: msg = "not found"
    case _:   msg = "other"
```

```rust
fn main() {
    let code = 404;
    let msg = match code {
        200 => "ok",
        400..=499 => "client error", // ranges work as patterns
        500 | 503 => "server error", // `|` means "or"
        _ => "other", // `_` is the catch-all
    };
    println!("{msg}");
}
```

Two differences from Python: `match` is an expression (it has a value, like `if`), and it must
be **exhaustive**. Forget a case and the compiler lists what you missed.

## Where the book covers this

- [Flow of Control](https://doc.rust-lang.org/rust-by-example/flow_control.html)
- [for and range](https://doc.rust-lang.org/rust-by-example/flow_control/for.html),
  [while](https://doc.rust-lang.org/rust-by-example/flow_control/while.html),
  [loop](https://doc.rust-lang.org/rust-by-example/flow_control/loop.html),
  [Returning from loops](https://doc.rust-lang.org/rust-by-example/flow_control/loop/return.html)
- [match](https://doc.rust-lang.org/rust-by-example/flow_control/match.html)
