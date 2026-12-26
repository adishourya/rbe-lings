# When does Rust go there by itself?

You wrote `order.len()` and not `(*order).len()`, although `order` was a `&String`. In some places
Rust follows the address by itself, in others you write the `*`. There's a system to it.

## By itself: where only the value makes sense

```rust
fn main() {
    let order = String::from("Tea");
    let prices = [350, 405];
    let (o, p) = (&order, &prices);

    println!("{}", o.len()); // a dot
    println!("{}", p[0]); // square brackets
    println!("{o}"); // printing
}
```

- **The dot** goes on until it finds what you ask for, also through several addresses. An address
  has no length of its own, so there's no doubt what you mean. C needs `->` for this.
- **Square brackets** do the same: `p[0]` is `(*p)[0]`.
- **Printing** shows the value.

This is also why you often don't notice that you have a reference at all.

## Comparing: both sides alike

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

You hardly ever want to know whether two things are in the same place. If you do, `std::ptr::eq`
says so in words. Python has both as well: `==` for the value, and `is` for the place.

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

But the two sides have to be the same kind of thing. A reference and a plain number aren't:

```rust,compile_fail
fn is_free(cents: &i32) -> bool {
    cents == 0 // error: can't compare `&i32` with an integer
}
# fn main() {}
```

`*cents == 0` works.

## You write it: where both could be meant

**Changing a number.** `cents = 0` could mean the address or the number, so you have to say which:

```rust
fn add_tip(cents: &mut i32) {
    *cents += 100;
}
# fn main() { let mut bill = 1250; add_tip(&mut bill); println!("{bill}"); }
```

In C, `cents += 100` without the `*` compiles, and then `cents` points 100 numbers further on,
wherever that is.

**Getting the value out.** If a function gives back an `i32` and you have a `&i32`, write `*cents`.

## Calculating is an exception

```rust
fn main() {
    let (soup, tea) = (650, 350);
    let (a, b) = (&soup, &tea);
    println!("{}", a + b); // 1000
}
```

`+`, `-`, `*` and `/` are made for `i32` *and* for `&i32`, because it would be tedious otherwise. So
`*a + *b` and `a + b` are the same.

> **In short:** `.`, `[]` and printing go there by themselves. `==` wants the same on both sides. To
> change a number or to take it out, write `*`. If you forget one, the compiler shows you where.
