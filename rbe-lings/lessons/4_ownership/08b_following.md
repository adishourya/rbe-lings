# When does Rust follow a reference?

A reference is an address. Yet you wrote `date.len()`, not `(*date).len()`. In many places Rust goes
to the value by itself.

## By itself

```rust
fn show(date: &String, amounts: &[i32]) {
    println!("{}", date.len()); // a dot
    println!("{}", amounts[0]); // square brackets
    println!("{date}"); // printing
}

fn main() {
    show(&String::from("2026-12-24"), &[350, 405]);
}
```

- **The dot** follows as many references as it takes. C needs `->` for that.
- **Square brackets** do the same: `date[0..4]` means `(*date)[0..4]`.
- **Printing** shows the value, never the address.
- **Passing it on:** a `&String` fits where a `&str` is wanted. Rust makes the view for you.

## Comparing

`==` and `<` between two references compare the *values*:

```rust
fn main() {
    let mine = String::from("tea");
    let yours = String::from("tea");
    let (a, b) = (&mine, &yours);
    println!("{}", a == b); // true: the same letters
    println!("{}", std::ptr::eq(a, b)); // false: in two places
}
```

You hardly ever want to know whether two things are in the same place. If you do,
`std::ptr::eq` says so in words.

**Why?** Because in C, `==` on two texts compares the addresses, and nearly everybody falls for it
once:

```c,wrong quiet
int main(void) {
    char mine[] = "tea";
    char yours[] = "tea";
    char *a = mine, *b = yours;
    printf("%s\n", a == b ? "same" : "different");   // different
}
# #include <stdio.h>
```

Python has both as well: `==` for the value, and `is` for the place.

## Where you write the `*`

**To change a number**, or replace the whole value:

```rust
fn add_tip(cents: &mut i32) {
    *cents += 100;
}
# fn main() { let mut bill = 1250; add_tip(&mut bill); println!("{bill}"); }
```

`cents += 100` would mean "change the address". C allows that, and then `cents` points 100 numbers
further on, wherever that is. In Rust it doesn't compile.

**To compare a reference with a plain value.** Both sides need to be the same kind of thing:

```rust,compile_fail
fn is_free(cents: &i32) -> bool {
    cents == 0 // error: can't compare `&i32` with an integer
}
# fn main() {}
```

`*cents == 0` works. So does `cents == &0`, but the first is easier to read.

> **In short:** `.`, `[]`, and printing follow by themselves. `==` wants the same on both sides, and
> compares values. To change a number, write `*`. If you forget one, the compiler tells you where.
