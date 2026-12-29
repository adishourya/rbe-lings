# Passing a reference on

What happens if you assign a reference to a second variable, or pass it to another function? That
depends on whether it's a `&` or a `&mut`.

## `&` is copied

```rust
fn main() {
    let order = String::from("Tea");
    let a = &order;
    let b = a; // copies the address
    println!("{a} {b}"); // both work
}
```

`let b = a;` copies the address that's stored in `a`. Now `a` and `b` have the same data address: both
point to `order`. They're still two variables, each with its own variable address.

That's allowed because a value can have any number of `&` references. So `&` is `Copy`, like a number.

## `&mut` moves

```rust,compile_fail
fn main() {
    let mut order = String::from("Tea");
    let a = &mut order;
    let b = a; // moves!
    b.push_str("!");
    a.push_str("?"); // error: borrow of moved value: `a`
}
```

A copy would give you two `&mut` references to one value, and only one is allowed. So `let b = a;` copies
a `&`, but moves a `&mut`.

## But after a call you can use it again

If a `&mut` moves, why does this work?

```rust
fn add_price(total: &mut i32, cents: i32) {
    *total += cents;
}

fn add_lunch(total: &mut i32) {
    add_price(total, 650);
    add_price(total, 350); // `total` is still here?
}

fn main() {
    let mut total = 0;
    add_lunch(&mut total);
    println!("{total}"); // 1000
}
```

`add_lunch` passes `total` to `add_price`, and then uses `total` again. That's possible because a call
doesn't move the `&mut`. The function borrows it **until the call ends**. This is called *reborrowing*.
While `add_price` runs, `add_lunch` can't use `total`, so there's still only one `&mut` in use at a time.

## When do you write `&`, and when not?

In `add_lunch` you write `add_price(total, 650)`, because `total` already is a `&mut i32`. In `main` you
write `add_lunch(&mut total)`, because there `total` is the number itself. So before you write a `&`,
ask: **which type do I have, and which type does the function want?**

| I have `x`, a | the function wants | I write |
|---|---|---|
| `i32` | `&i32` | `&x` |
| `i32` | `&mut i32` | `&mut x` |
| `&i32` | `&i32` | `x` |
| `&mut i32` | `&mut i32` | `x` |
| `&mut i32` | `&i32` | `x` |
| `&i32` | `&mut i32` | not possible |
| `&i32` or `&mut i32` | `i32` | `*x` |

One row says "not possible", and that's important: if you may only read a value, you can't let another
function change it.
