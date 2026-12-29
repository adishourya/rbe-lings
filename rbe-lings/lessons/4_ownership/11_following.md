# When do you need the `*`?

You wrote `order.len()` and not `(*order).len()`, although `order` was a `&String`. In some places Rust
follows a reference for you. In others you have to write the `*`.

## Rust follows it for you: `.`, `[ ]` and printing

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

- **A dot:** in `o.len()`, Rust follows `o` until it finds something that has a `len`. That works through
  several references, too. In C you'd write `->`.
- **Square brackets:** `p[0]` means `(*p)[0]`.
- **Printing:** `{o}` prints the value, not the address.

So you can easily overlook that a variable is a reference.

## `==` and `<` compare the values

Between two references, `==` and `<` compare the **values** they point to, not the addresses:

```rust
fn main() {
    let mine = String::from("tea");
    let yours = String::from("tea");
    let (a, b) = (&mine, &yours);
    println!("{}", a == b); // true: the same letters
    println!("{}", std::ptr::eq(a, b)); // false: two different addresses
}
```

You rarely need to know whether two references store the same data address. If you do, use
`std::ptr::eq`. Python has both, too: `==` compares the values, and `is` tells you whether it's the same
object.

In C, `==` between two texts compares the addresses. Nearly everybody gets that wrong once:

```c,wrong quiet
int main(void) {
    char mine[] = "tea";
    char yours[] = "tea";
    char *a = mine, *b = yours;
    printf("%s\n", a == b ? "same" : "different");   // different
}
# #include <stdio.h>
```

In Rust both sides must have the same type. You can't compare a reference with a number:

```rust,compile_fail
fn is_free(cents: &i32) -> bool {
    cents == 0 // error: can't compare `&i32` with an integer
}
# fn main() {}
```

`*cents == 0` works.

## You write the `*`: changing or returning a number

**To change a number**, write `*`. `cents = 0` would change the reference, and `*cents = 0` changes the
number:

```rust
fn add_tip(cents: &mut i32) {
    *cents += 100;
}
# fn main() { let mut bill = 1250; add_tip(&mut bill); println!("{bill}"); }
```

In C, `cents += 100` without the `*` compiles. It changes the address, so `cents` then points to some
other memory.

**To return a number**, write `*` too: if the function returns an `i32` and you have a `&i32`, return
`*cents`.

## With `+`, `-`, `*` and `/` you can leave it out

```rust
fn main() {
    let (soup, tea) = (650, 350);
    let (a, b) = (&soup, &tea);
    println!("{}", a + b); // 1000
}
```

These work for `i32` and for `&i32`. So `*a + *b` and `a + b` give the same result.

> **In short:** with `.`, `[ ]` and printing, Rust follows the reference for you. `==` needs the same type
> on both sides. To change a number, or to return it, write `*`. If you forget it, the compiler tells
> you where.
