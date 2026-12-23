# Text, piece by piece

```rust
fn main() {
    let text = "Café, 2 cakes";
    for c in text.chars() {
        if c.is_alphabetic() {
            print!("{c}"); // Cafécakes
        }
    }
    println!();
    for word in text.split_whitespace() {
        println!("{word}"); // Café,   2   cakes
    }
    for line in "first\nsecond".lines() {
        println!("[{line}]");
    }
}
```

More that you'll need: `text.split(',')`, `text.trim()` (without spaces at the ends),
`text.starts_with("Ca")`, `text.replace("2", "two")`, and `text.contains("cake")`.

`split_once` cuts at the first place it finds, and gives an `Option` of both halves:

```rust
fn main() {
    if let Some((name, amount)) = "Tea: 350".split_once(": ") {
        println!("{name} = {amount}");
    }
}
```

## Why is there no `text[0]`?

```rust
fn main() {
    let text = "Café";
    println!("{} {}", text.len(), text.chars().count()); // 5 4
}
```

Text is stored as UTF-8. English letters take one byte, `é` two, `中` three and `🦀` four. So the
fourth letter isn't at a known place: you have to walk there. `text[3]` would look quick and give
you half a letter. Rust makes you say what you mean: `chars()` for letters, `bytes()` for bytes.

## The usual mistake in C

```c,wrong,quiet
int main(void) {
    char name[] = "José";
    int len = strlen(name);        // 5, not 4
    for (int i = 0; i < len / 2; i++) {
        char c = name[i];          // turn it around, byte by byte
        name[i] = name[len - 1 - i];
        name[len - 1 - i] = c;
    }
    printf("%s\n", name);          // two broken bytes, then "soJ"
}
# #include <stdio.h>
# #include <string.h>
```

It works in every test with English names. In Rust, a `String` is always valid text, so a program
can't produce half letters by accident.
