# Repeating: `while` and `loop`

`while` repeats as long as a condition is true, as in Python and C:

```rust
fn main() {
    let mut saved = 0;
    let mut weeks = 0;
    while saved < 10000 {
        saved += 1500;
        weeks += 1;
    }
    println!("{weeks} weeks"); // 7 weeks
}
```

`loop` repeats forever, until `break` jumps out. `continue` skips to the next round.

```rust
fn main() {
    let mut n = 0;
    loop {
        n += 1;
        if n % 2 == 1 {
            continue; // skip the odd ones
        }
        if n > 6 {
            break;
        }
        println!("{n}"); // 2, 4, 6
    }
}
```

**Why not just `while true`?** The compiler knows that a `loop` ends only at a `break`. So a `loop`
can have a value: the one you give to `break`.

```rust
fn main() {
    let mut debt = 40000;
    let mut months = 0;
    let last_payment = loop {
        months += 1;
        if debt <= 12500 {
            break debt; // the value of the whole loop
        }
        debt -= 12500;
    };
    println!("{months} months, the last one {last_payment}"); // 4 months, the last one 2500
}
```

If your loop never ends, the course stops it after 10 seconds. In your own terminal, press
`ctrl+c`.
