# Borrowing a part: slices

You can also borrow just a part of a text. The range says where it starts, and before which position it
ends:

```rust
fn main() {
    let date = String::from("2026-12-24");
    let year = &date[0..4];
    let day = &date[8..]; // from 8 to the end
    println!("{day} {year}"); // 24 2026
}
```

`year` and `day` are **slices**. A slice is a reference to a part. It copies no letters, and only stores
where the part begins and how long it is. The type of a text slice is `&str`.

Text in double quotes is a `&str`, too: its letters are stored in the program itself.

- **`String`** owns its text, and can grow.
- **`&str`** is a reference to text that something else owns.

So if a function only reads a text, let it take a `&str`. Then you can pass it both:

```rust
fn is_long(name: &str) -> bool {
    name.len() > 10
}

fn main() {
    let shop = String::from("Café Luna");
    println!("{}", is_long(&shop)); // a reference to a String
    println!("{}", is_long("Bakery on the Corner")); // or a text in quotes
}
```

## Slices of an array

This works for arrays, too. `&[i32]` is a slice of any number of `i32`, so one function can handle every
length. In chapter 2 it had to be exactly 7.

```rust
fn total(amounts: &[i32]) -> i32 {
    let mut sum = 0;
    for cents in amounts {
        sum += *cents; // `cents` is a reference: follow it
    }
    sum
}

fn main() {
    let week = [350, 0, 1200, 480, 2350, 999, 0];
    println!("{}", total(&week)); // the whole week
    println!("{}", total(&week[5..])); // only the weekend
}
```

> **Footgun** Positions in a text count *bytes*, and `é` takes two. `&"Café"[0..4]` would cut the `é` in
> half, so the program stops with an error. Only use positions if you know what's there, as in a date.
> Chapter 7 shows how to go through a text letter by letter.

## The usual mistake in C

```c,wrong
int total(const int *amounts, int len) {
    int sum = 0;
    for (int i = 0; i < len; i++)
        sum += amounts[i];
    return sum;
}

int main(void) {
    int week[7] = {350, 0, 1200, 480, 0, 950, 700};
    printf("%d\n", total(week, sizeof week)); // that's 28 bytes, not 7 numbers
}
# #include <stdio.h>
```

In C you pass the address and the length separately. If the length is wrong, the function reads past the
end. A slice stores both together, so they always match.
