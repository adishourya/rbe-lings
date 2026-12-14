# Expressions, and returning without `return`

**The quirk:** in Rust a block `{ ... }` has a value: its last line, *if that line has no
semicolon*. That's how most functions return. The `;` is not decoration; it changes meaning.

## Statements and expressions

- An **expression** produces a value: `2 + 3`, `x * 2`, `name.len()`, `if a { 1 } else { 2 }`.
- A **statement** does something and produces nothing: `let x = 5;`, or any expression with
  a `;` after it.

Adding `;` to an expression throws its value away. What's left is `()`, "the unit value",
Rust's version of Python's implicit `None` from a function with no `return`.

## The last expression is the return value

```python
def square(x: int) -> int:
    return x * x
```

```rust
fn square(x: i32) -> i32 {
    x * x // no `;` and no `return`: this is the function's value
}

fn main() {
    println!("{}", square(4)); // 16
}
```

Any block works the same way, not only function bodies:

```rust
fn main() {
    let total = {
        let a = 3;
        let b = 4;
        a * b // the block's value
    };
    println!("{total}"); // 12
}
```

## `return` is for leaving early

`return x;` exists and works just like Python's. Idiomatic Rust uses it only to leave before
the end, and lets the last expression handle the normal case:

```rust
fn safe_div(a: i32, b: i32) -> i32 {
    if b == 0 {
        return 0; // early exit
    }
    a / b // normal exit
}

fn main() {
    println!("{} {}", safe_div(7, 2), safe_div(7, 0)); // 3 0
}
```

## `if` is an expression: Rust's ternary

```python
sign = "neg" if n < 0 else "pos"
```

```rust
fn main() {
    let n = -3;
    let sign = if n < 0 { "neg" } else { "pos" };
    println!("{sign}");
}
```

Both branches must have the same type, and you need the `else` (otherwise what would the
value be?). `match` is an expression too.

## The classic mistake: a stray `;`

```rust,compile_fail
fn double(x: i32) -> i32 {
    x * 2;
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:1:22
  |
1 | fn double(x: i32) -> i32 {
  |    ------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     x * 2;
  |          - help: remove this semicolon to return this value
```

Read it as: "you promised an `i32`, but the `;` turned the last line into a statement, so the
body is worth `()`." The help line points at the exact semicolon. Whenever you see
`expected X, found ()`, look for a stray `;` first.

## Where the book covers this

- [Expressions](https://doc.rust-lang.org/rust-by-example/expression.html)
- [Functions](https://doc.rust-lang.org/rust-by-example/fn.html)
- [if/else](https://doc.rust-lang.org/rust-by-example/flow_control/if_else.html)
