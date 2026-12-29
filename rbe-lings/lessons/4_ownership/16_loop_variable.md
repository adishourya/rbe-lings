# What is `n` in `for n in amounts`?

```rust
fn show(amounts: &[i32]) {
    for n in amounts {
        println!("{n}");
    }
}

fn main() {
    show(&[350, 405]);
}
```

This prints 350 and 405, so is `n` a number? No, it's a `&i32`: a reference to a number in the list.
Printing follows references for you, so you don't see it. To find out what type a variable has, write
down a type and look at what the compiler says:

```rust,compile_fail
fn show(amounts: &[i32]) {
    for n in amounts {
        let x: i32 = n; // error: expected `i32`, found `&i32`
        println!("{x}");
    }
}
# fn main() {}
```

(Your editor may also show the type next to `n`.)

## Two ways to get the number

Both are common:

```rust
fn total(amounts: &[i32]) -> i32 {
    let mut sum = 0;
    for n in amounts {
        sum += *n; // follow the reference
    }
    sum
}

fn highest(amounts: &[i32]) -> i32 {
    let mut best = amounts[0];
    for &n in amounts {
        // here `n` is an i32
        if n > best {
            best = n;
        }
    }
    best
}

fn main() {
    println!("{} {}", total(&[350, 405]), highest(&[350, 405]));
}
```

In `total`, `n` is a reference, and `*n` is the number.

In `highest`, it says `for &n in amounts`, and `n` is the number. What you write between `for` and `in` is a
*pattern*. Each item is a reference, so it matches `&` followed by something, and `n` becomes that
something. So in a pattern, `&` doesn't make a reference. It **removes** one.

## Why doesn't the loop give me the value itself?

For numbers it could, since copying them is cheap. But look at a list of texts:

```rust,compile_fail
fn count_letters(names: &[String]) -> usize {
    let mut sum = 0;
    for &name in names { // error: cannot move out of a shared reference
        sum += name.len();
    }
    sum
}
# fn main() {}
```

Each `String` in the list is owned by the list. If the loop moved it into `name`, then `name` would be the
owner, and the `String` would be dropped at the end of each round. The list would still have it, with the
data address of a freed text. Besides, the function only borrows the list, so it can't move anything out
of it.

So if you **borrow a list, you also borrow its items**. For texts that's usually enough: `name.len()`
works with a reference, too.

If you own the list, you can choose:

```rust
fn main() {
    let names = [String::from("Ann"), String::from("Ben")];
    for name in &names {
        println!("{name}"); // a &String: borrowed
    }
    for name in names {
        println!("{name}"); // a String: moved out of the list
    }
    // `names` can't be used here any more
}
```

> **In short:** `for x in &list` gives you a reference to each item. `for x in list` moves each item out, and
> you can't use the list after that. If `list` is already a reference, you always get references.
