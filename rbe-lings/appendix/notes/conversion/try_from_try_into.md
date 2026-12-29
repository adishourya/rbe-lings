Some conversions can fail: 300 doesn't fit in a `u8`, and "maybe" isn't a number. `TryFrom` is
`From` with a `Result`.

<!-- page -->

### When to use it

At the edge of your program, where values come in from outside. Check once there, and turn the raw
value into a type that is always valid:

```rust
struct Percentage(u8);

impl TryFrom<i64> for Percentage {
    type Error = String;
    fn try_from(n: i64) -> Result<Self, String> {
        match n {
            0..=100 => Ok(Percentage(n as u8)),
            _ => Err(format!("{n} is not a percentage")),
        }
    }
}

fn main() {
    for n in [42, 250] {
        match Percentage::try_from(n) {
            Ok(p) => println!("{} %", p.0),
            Err(e) => println!("{e}"),
        }
    }
}
```

Every function that takes a `Percentage` can then skip the check.

### In C, and why Rust differs

`unsigned char p = 300;` compiles and stores 44. If you want a check, you write it, and return
something like -1 for "failed", which the caller may forget to look at. A `Result` can't be mistaken
for the value, since you have to open it first.
