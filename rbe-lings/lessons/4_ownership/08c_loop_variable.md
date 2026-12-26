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

It prints 350 and 405, so `n` is a number? No: it's a `&i32`. Printing follows references by itself,
and so it hides what you have. To find out what something really is, write down a type and let the
compiler object:

```rust,compile_fail
fn show(amounts: &[i32]) {
    for n in amounts {
        let x: i32 = n; // error: expected `i32`, found `&i32`
        println!("{x}");
    }
}
# fn main() {}
```

(Your editor may show the type behind `n`, too.)

## Getting at the number

Two ways, both common:

```rust
fn total(amounts: &[i32]) -> i32 {
    let mut sum = 0;
    for n in amounts {
        sum += *n; // go there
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

`for &n in amounts` looks as if it *made* a reference. It's the other way round. What stands after
`for` is a shape: "each thing looks like `&` something; call that something `n`". So the `&` comes
off.

## Why doesn't the loop just give me the value?

With numbers it could: copying one costs nothing. But think of a list of texts:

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

Every `String` has one owner, and here that's the list. If the loop gave you the `String` itself, it
would be yours, and cleaned up at the end of each round. The list would be left with addresses of
letters that are gone. And the list isn't even yours: `names` is only lent to you.

So the loop can only do with the parts what you may do with the whole: **if you were lent the list,
you're lent its parts.** For texts that's all you need, since `name.len()` follows by itself.

If the list is your own, you choose:

```rust
fn main() {
    let names = [String::from("Ann"), String::from("Ben")];
    for name in &names {
        println!("{name}"); // a &String: only lent
    }
    for name in names {
        println!("{name}"); // a String: moved out, now ours
    }
    // `names` is gone here
}
```

> **In short:** `for x in &list` lends you each thing, `for x in list` gives it to you and uses up
> the list. If `list` is itself a reference, you can only be lent things.
