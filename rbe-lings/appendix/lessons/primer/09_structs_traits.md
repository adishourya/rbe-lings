# Structs, `impl` and traits

**The quirk:** there are no classes. Data goes in a `struct`, methods go in a separate `impl`
block, and shared behaviour is a *trait*. `Display` and `Debug` are traits: Rust's `__str__`
and `__repr__`. The page on Display asks you to implement `Display` before it explains any of this.

## class → struct + impl

```python
@dataclass
class Point:
    x: float
    y: float
    def norm(self) -> float:
        return (self.x**2 + self.y**2) ** 0.5
```

```rust
#[derive(Debug)] // like @dataclass's auto repr
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn norm(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

fn main() {
    let p = Point { x: 3.0, y: 4.0 };
    println!("{} {:?}", p.norm(), p); // 5 Point { x: 3.0, y: 4.0 }
}
```

There is no inheritance. Code reuse comes from traits instead.

## Traits are like protocols

A trait names some methods a type promises to have, like `typing.Protocol` or an ABC. You opt
in explicitly with `impl Trait for Type`. Python's dunder methods map onto standard traits:

| Python | Rust trait |
| --- | --- |
| `__str__` | `fmt::Display` (`{}`) |
| `__repr__` | `fmt::Debug` (`{:?}`) |
| `__eq__` | `PartialEq` (`==`) |
| `__add__` | `ops::Add` (`+`) |
| `__iter__` | `IntoIterator` |

`#[derive(Debug, PartialEq)]` writes the obvious impls for you. `Display` can't be derived:
only you know how your type should look to a user.

## `Display`, piece by piece

```rust
use std::fmt; // the fmt module

struct List(Vec<i32>); // a "tuple struct": one unnamed field, `self.0`

impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[")?;
        for (i, v) in self.0.iter().enumerate() {
            if i != 0 {
                write!(f, ", ")?;
            }
            write!(f, "{v}")?;
        }
        write!(f, "]")
    }
}

fn main() {
    println!("{}", List(vec![1, 2, 3])); // [1, 2, 3]
}
```

- `impl fmt::Display for List`: "here is how `List` fulfils the `Display` trait".
- `fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result`: the one method the trait requires.
  Copy this signature; it never changes. `f` is where the text goes, like a file handle.
- `write!(f, ...)`: `format!`, but written into `f`. It returns a `fmt::Result`, because
  writing can fail (think of a closed pipe).
- `?` after `write!`: "if that failed, return the error now; otherwise carry on". Like letting
  an exception propagate. The 10th lesson covers it.
- The last `write!` has no `?` and no `;`: its `fmt::Result` *is* the function's return value
  (lesson 3).

`println!("{}", x)` calls your `fmt` behind the scenes, as `print(x)` calls `__str__`.

## Where the book covers this

- [Structures](https://doc.rust-lang.org/rust-by-example/custom_types/structs.html)
- [Display](https://doc.rust-lang.org/rust-by-example/hello/print/print_display.html),
  [Testcase: List](https://doc.rust-lang.org/rust-by-example/hello/print/print_display/testcase_list.html)
- [Traits](https://doc.rust-lang.org/rust-by-example/trait.html),
  [Derive](https://doc.rust-lang.org/rust-by-example/trait/derive.html)
