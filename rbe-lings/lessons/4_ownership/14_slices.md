# Lending a part: slices

You can lend part of a text too. The range says from which position, and before which:

```rust
fn main() {
    let date = String::from("2026-12-24");
    let year = &date[0..4];
    let day = &date[8..]; // from 8 to the end
    println!("{day} {year}"); // 24 2026
}
```

`year` copies nothing. It only knows where the part starts and how long it is. Such a view has the
type `&str`. And now the riddle from chapter 1 is solved: text in double quotes is a `&str` as
well, a view of letters that are stored inside the program.

- **`String`** owns its letters and can grow.
- **`&str`** looks at letters that belong to someone else.

So a function that only reads should ask for `&str`. Then you can give it both:

```rust
fn is_long(name: &str) -> bool {
    name.len() > 10
}

fn main() {
    let shop = String::from("Café Luna");
    println!("{}", is_long(&shop)); // a String, lent
    println!("{}", is_long("Bakery on the Corner")); // or a text in quotes
}
```

## Parts of an array

This works for arrays too. `&[i32]` is a view of any number of `i32`, so one function can handle
every length. In chapter 2 it had to be exactly 7.

```rust
fn total(amounts: &[i32]) -> i32 {
    let mut sum = 0;
    for cents in amounts {
        sum += *cents; // each `cents` is a reference: go there
    }
    sum
}

fn main() {
    let week = [350, 0, 1200, 480, 2350, 999, 0];
    println!("{}", total(&week)); // the whole week
    println!("{}", total(&week[5..])); // only the weekend
}
```

> **Footgun** The positions in a text count *bytes*, and `é` takes two. `&"Café"[0..4]` would cut
> the `é` in half, so the program stops with a message. Cut only where you know what's there, as in
> a date. How to go through a text letter by letter comes in chapter 7.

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

In C you pass an address and, separately, a length. If the two disagree, it reads past the end. A
slice keeps them together, so they can't.
