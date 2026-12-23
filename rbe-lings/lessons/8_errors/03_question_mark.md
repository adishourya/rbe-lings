# Passing it on: `?`

Reading three amounts with `match` each time gets long, and most of it says "if it's an error, hand
it to my caller". That's what `?` does:

```rust
fn cents(text: &str) -> Result<i32, String> {
    match text.parse() {
        Ok(n) => Ok(n),
        Err(_) => Err(format!("\"{text}\" isn't an amount")),
    }
}

fn total(a: &str, b: &str, c: &str) -> Result<i32, String> {
    let sum = cents(a)? + cents(b)? + cents(c)?;
    Ok(sum)
}

fn main() {
    println!("{:?}", total("1", "2", "3")); // Ok(6)
    println!("{:?}", total("1", "x", "y")); // Err("\"x\" isn't an amount")
}
```

`cents(b)?` means: if it's `Ok`, take the value out and go on. If it's `Err`, leave the function
right here and give that error back. You can see each place where the function may end early, and
it's only one sign.

It works with `Option` too, and leaves with `None`:

```rust
fn first_letter_of_second_word(text: &str) -> Option<char> {
    let word = text.split_whitespace().nth(1)?;
    word.chars().next()
}

fn main() {
    println!("{:?}", first_letter_of_second_word("green tea")); // Some('t')
}
```

So the function itself has to give back a `Result` (or an `Option`). That's what the error
`the ? operator can only be used in a function that returns Result or Option` wants to tell you.

## The usual mistake in C

```c,wrong
int main(void) {
    FILE *f = fopen("/no/such/file", "r"); // gives NULL
    char line[100];
    fgets(line, sizeof line, f);           // not checked
    printf("%s", line);
}
# #include <stdio.h>
```

Every call can fail, and after each you should write three lines to check it. People skip that "for
now". Most error handling in C goes wrong by simply not being there. In Rust you can't get to the
file without going through the `Result`, and `?` makes the right way the short way.
