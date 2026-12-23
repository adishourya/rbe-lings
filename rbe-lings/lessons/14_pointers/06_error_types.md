# Several kinds of error, one `?`

This was promised in chapter 8. A function reads a file, which may fail with an `io::Error`, and
then a number, which may fail with a `ParseIntError`. Which type does it give back?

**The quick way: a box for any error.** All errors have the trait `Error`:

```rust
use std::error::Error;

fn sum(text: &str) -> Result<i32, Box<dyn Error>> {
    let mut total = 0;
    for part in text.split(',') {
        total += part.parse::<i32>()?; // a ParseIntError
    }
    if total < 0 {
        return Err("below zero".into()); // a text works too
    }
    Ok(total)
}

fn main() {
    for text in ["1,2", "1,x", "-5"] {
        match sum(text) {
            Ok(n) => println!("{n}"),
            Err(e) => println!("Error: {e}"),
        }
    }
}
```

`?` doesn't only pass an error on, it also converts it with `From` (chapter 10). Any error can be
turned into a `Box<dyn Error>`. That's ideal for `main` and small programs:
`fn main() -> Result<(), Box<dyn Error>>`.

**The thorough way: your own enum**, if callers should react to the cases:

```rust
use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ReadError {
    NotANumber(ParseIntError),
    BelowZero(i32),
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ReadError::NotANumber(e) => write!(f, "not a number: {e}"),
            ReadError::BelowZero(n) => write!(f, "{n} is below zero"),
        }
    }
}

impl Error for ReadError {} // needs Debug and Display, and nothing more

impl From<ParseIntError> for ReadError {
    fn from(e: ParseIntError) -> Self {
        ReadError::NotANumber(e)
    }
}

fn amount(text: &str) -> Result<i32, ReadError> {
    let n = text.parse()?; // converted by the `From` above
    if n < 0 { Err(ReadError::BelowZero(n)) } else { Ok(n) }
}

fn main() {
    println!("{:?}", amount("5"));
    if let Err(e) = amount("x") {
        println!("{e}");
    }
}
```

If you need a conversion in one place only, `map_err` is shorter:
`text.parse().map_err(ReadError::NotANumber)?`.

> **Curious?** Isn't that a lot to write? Yes. So most people use a crate: `thiserror` writes these
> `impl`s for you (for libraries), and `anyhow` is a more comfortable `Box<dyn Error>` (for
> programs). Now you know what they do.
