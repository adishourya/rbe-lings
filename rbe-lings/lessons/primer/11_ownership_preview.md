# Ownership: the one new idea

**The quirk:** in Python, `b = a` makes two names for one object. In Rust, `let b = a;` usually
**moves** the value: `a` is no longer usable. Lending without moving is `&` (read) or `&mut`
(write). This is the one idea Python has no equivalent for. Chapter 12 covers it properly;
here is just enough to read the errors you'll hit before then.

## Moves

```python
a = [1, 2]
b = a          # both names point at one list
print(a, b)    # fine
```

```rust,compile_fail
fn main() {
    let s = String::from("hi");
    let t = s; // the String moves into `t`
    println!("{s} {t}");
}
```

```text
error[E0382]: borrow of moved value: `s`
2 |     let s = String::from("hi");
  |         - move occurs because `s` has type `String`, which does not implement the `Copy` trait
3 |     let t = s;
  |             - value moved here
4 |     println!("{s} {t}");
  |                ^ value borrowed here after move
help: consider cloning the value if the performance cost is acceptable
```

Every value has exactly one owner, and when the owner goes out of scope the value is freed.
That replaces Python's garbage collector. Fixes: use `t` only, or `s.clone()` to make a real
copy, or lend it with `&s`.

Small plain values (`i32`, `f64`, `bool`, `char`) are `Copy`: `let b = a;` copies them and
both stay usable. Moves matter for things that own memory: `String`, `Vec`, `HashMap`, structs.

Passing to a function moves too: `fn take(s: String)` swallows the `String`. That's why
functions usually take `&str` or `&Vec<T>`.

## Borrowing: `&` and `&mut`

```rust
fn total(xs: &[i32]) -> i32 { // borrows to read
    xs.iter().sum()
}

fn add_one(xs: &mut Vec<i32>) { // borrows to change
    xs.push(1);
}

fn main() {
    let mut v = vec![1, 2];
    add_one(&mut v);
    println!("{} {:?}", total(&v), v); // v is still ours
}
```

The rule: at any moment you may have **many `&`** or **one `&mut`**, never both. That rule is
what stops "list changed size during iteration" bugs at compile time:

```rust,compile_fail
fn main() {
    let mut v = vec![1];
    let first = &v[0];
    v.push(2); // might reallocate, leaving `first` dangling
    println!("{first}");
}
```

```text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
```

## Reading borrow errors

- "value moved here" / "borrow of moved value": you gave it away. Borrow (`&`) or `.clone()`.
- "cannot borrow as mutable": add `mut` to the `let`, or pass `&mut`.
- "also borrowed as immutable": finish using the `&` before you change the value.
- "does not live long enough": a reference outlives what it points to. Return an owned value
  (`String`, not `&str`).

When stuck early on, `.clone()` is a fine escape hatch. Learn the proper fix in chapter 12.

## Where the book covers this

- [Scoping rules](https://doc.rust-lang.org/rust-by-example/scope.html)
- [Ownership and moves](https://doc.rust-lang.org/rust-by-example/scope/move.html)
- [Borrowing](https://doc.rust-lang.org/rust-by-example/scope/borrow.html),
  [Mutability](https://doc.rust-lang.org/rust-by-example/scope/borrow/mut.html)
- The Book: [What is ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
