# `Option`, `Result` and `?`

**The quirk:** there is no `None` hiding in every variable and there are no exceptions. A value
that might be missing has type `Option<T>`; an operation that might fail returns `Result<T, E>`.
The `?` operator is how you "let the error propagate".

## `Option`: a value or nothing

```python
ages = {"ann": 31}
age = ages.get("bo")      # None
if age is not None:
    print(age + 1)
```

```rust
use std::collections::HashMap;

fn main() {
    let ages = HashMap::from([("ann", 31)]);
    let age: Option<&i32> = ages.get("bo"); // Some(&31) or None
    match age {
        Some(a) => println!("{}", a + 1),
        None => println!("unknown"),
    }
    if let Some(a) = ages.get("ann") { // one-case match
        println!("ann is {a}");
    }
    println!("{}", ages.get("bo").unwrap_or(&0)); // like d.get(k, 0)
}
```

The point: you **can't** do `age + 1` on an `Option`. The compiler makes you handle `None`
first, so `TypeError: unsupported operand type(s) for +: 'NoneType'` can't happen.

## `Result`: success or an error

```python
try:
    n = int("42x")
except ValueError as e:
    print("bad:", e)
```

```rust
fn main() {
    match "42x".parse::<i32>() { // Result<i32, ParseIntError>
        Ok(n) => println!("got {n}"),
        Err(e) => println!("bad: {e}"),
    }
}
```

## `?`: let it propagate

In Python you let an exception fly up by not catching it. In Rust you write `?`:

```rust
use std::num::ParseIntError;

fn add_strs(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x = a.parse::<i32>()?; // on Err: return that Err right now
    let y = b.parse::<i32>()?; // on Ok: unwrap the value and continue
    Ok(x + y)
}

fn main() {
    println!("{:?}", add_strs("2", "3")); // Ok(5)
    println!("{:?}", add_strs("2", "x")); // Err(ParseIntError { kind: InvalidDigit })
}
```

`?` only works inside a function that itself returns `Result` (or `Option`, for `Option`
values). That's why the error is visible in the signature: callers can see it may fail.

## `unwrap`, `expect` and `panic!`

- `.unwrap()`: "give me the value; if it's `None`/`Err`, crash". Fine in tests and quick
  scripts, like not bothering with `try`.
- `.expect("why")`: the same, with your message.
- `panic!("msg")`: crash on purpose. Like a `raise` nobody catches. Panics are for bugs, not for
  expected failures like bad input; those are `Result`s.

## Where the book covers this

- [Error handling](https://doc.rust-lang.org/rust-by-example/error.html)
- [`Option` & `unwrap`](https://doc.rust-lang.org/rust-by-example/error/option_unwrap.html),
  [Unpacking options with `?`](https://doc.rust-lang.org/rust-by-example/error/option_unwrap/question_mark.html)
- [`Result`](https://doc.rust-lang.org/rust-by-example/error/result.html),
  [Introducing `?`](https://doc.rust-lang.org/rust-by-example/error/result/enter_question_mark.html)
- [if let](https://doc.rust-lang.org/rust-by-example/flow_control/if_let.html)
