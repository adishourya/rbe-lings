# Lending on what you were lent

What happens if you give a reference to somebody else? That depends on which one it is.

## `&` is copied

```rust
fn main() {
    let order = String::from("Tea");
    let a = &order;
    let b = a; // copies the address
    println!("{a} {b}"); // both work
}
```

You may lend something to as many lookers as you like. So another copy of the address does no harm,
and `&` is `Copy`, just like a number. The text stays where it is, with one owner.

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

Of course: with a copy there would be two changers. So the same `let b = a;` copies a `&` and moves a
`&mut`. It's the rule "many lookers, or one changer" again.

## But functions give it back

If `&mut` moves, then this shouldn't work, should it?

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

It does, because in a call Rust doesn't move the `&mut`. It **lends it on** for as long as the call
lasts. While `add_price` runs, `add_lunch` can't use `total`. Afterwards it can again, and there was
only ever one changer at a time. The word for it is *reborrowing*.

## One `&` too many

In `add_lunch` it's `add_price(total, 650)`, without `&mut`. `total` is a `&mut i32` already. In
`main`, `total` is the number itself, so there you need it. Before you write a `&`, ask: **what do I
have, and what does the function want?**

| I have | it wants | I write |
|---|---|---|
| `i32` | `&i32` | `&x` |
| `i32` | `&mut i32` | `&mut x` |
| `&i32` | `&i32` | `x` |
| `&mut i32` | `&mut i32` | `x` |
| `&mut i32` | `&i32` | `x` (a changer may also look) |
| `&i32` | `&mut i32` | not possible |
| `&i32` or `&mut i32` | `i32` | `*x` |

The last but one is the point of it all: if somebody lets you look, you can't give anybody the right to
change it.
