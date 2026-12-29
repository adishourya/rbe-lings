# Strings and collections

**The quirk:** Rust has two string types, `String` and `&str`. You can't index a string with
`s[0]`, lists have no negative indices, and `len()` of a string counts bytes, not characters.

## `String` versus `&str`

- `String` *owns* its text and can grow. Like a Python `str` you are building up.
- `&str` is a *borrowed view* of some text: a string literal, or a slice of a `String`.

```rust
fn shout(s: &str) -> String { // take a view, give back a new owned String
    let mut out = String::from(s);
    out.push_str("!");
    out.to_uppercase()
}

fn main() {
    let lit: &str = "hi"; // literals are &str
    let owned: String = lit.to_string(); // &str -> String
    let view: &str = &owned; // String -> &str, for free
    println!("{} {}", shout(view), shout(lit));
}
```

Rule of thumb: parameters take `&str` (accepts both), structs and return values hold `String`.
`"a" + "b"` doesn't compile; use `format!("{a}{b}")` or `push_str`.

## `Vec` is `list`

```python
xs = [3, 1, 2]
xs.append(4)
xs[0], xs[-1], len(xs), xs[1:3]
```

```rust
fn main() {
    let mut xs = vec![3, 1, 2];
    xs.push(4);
    let last = xs[xs.len() - 1]; // no xs[-1]
    println!("{} {} {} {:?}", xs[0], last, xs.len(), &xs[1..3]);
    println!("{:?}", xs.last()); // Some(4): the safe way
}
```

A `Vec` holds **one** type. `xs[10]` on a short list panics, like `IndexError`; `xs.get(10)`
returns `None` instead. Slices use `..` like ranges: `&xs[1..3]`, `&xs[..2]`, `&xs[2..]`.

## `HashMap` is `dict`

```rust
use std::collections::HashMap; // not in the prelude

fn main() {
    let mut ages = HashMap::new();
    ages.insert("ann", 31);
    ages.insert("bo", 25);
    *ages.entry("bo").or_insert(0) += 1; // like d[k] = d.get(k, 0) + 1
    println!("{:?} {}", ages.get("ann"), ages.len()); // Some(31) 2
    for (name, age) in &ages {
        println!("{name}: {age}");
    }
}
```

Like a dict, iteration order isn't guaranteed (it isn't insertion order, either).

## Bytes versus characters

Rust strings are UTF-8. `len()` gives the size in **bytes**; Python's `len()` counts characters.

```rust
fn main() {
    let s = "héllo";
    println!("{} {}", s.len(), s.chars().count()); // 6 5
    let first = s.chars().next(); // Some('h'): there is no s[0]
    println!("{first:?} {}", &s[0..1]); // byte slicing works on char boundaries only
}
```

`s[0]` doesn't compile, because a byte index might land in the middle of `é`. Use `.chars()`
to walk characters.

## Where the book covers this

- [Strings](https://doc.rust-lang.org/rust-by-example/std/str.html)
- [Vectors](https://doc.rust-lang.org/rust-by-example/std/vec.html)
- [HashMap](https://doc.rust-lang.org/rust-by-example/std/hash.html)
- [Arrays and Slices](https://doc.rust-lang.org/rust-by-example/primitives/array.html)
