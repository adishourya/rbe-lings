# Functions and methods

**The quirk:** every parameter needs a type, there are no default or keyword arguments, and
methods take `self` in one of several forms: `&self`, `&mut self` or `self`.

## Signatures are typed, always

```python
def area(w: float, h: float) -> float:
    return w * h
```

```rust
fn area(w: f64, h: f64) -> f64 {
    w * h
}

fn main() {
    println!("{}", area(2.0, 3.5));
}
```

Python type hints are optional and unchecked. Rust's are required and checked. Inside a function
body the compiler infers types; at the boundary you write them. No return type means `-> ()`.

## No default or keyword arguments

```python
def greet(name, greeting="hello"):
    ...
greet("ann", greeting="hi")
```

Rust has neither. Common replacements: two functions (`greet` and `greet_with`), an
`Option<&str>` parameter, or a struct of settings. You'll also see the "builder" pattern later.
Arguments are always positional.

## Methods live in an `impl` block

```python
class Counter:
    def __init__(self):
        self.n = 0
    def get(self):
        return self.n
    def bump(self):
        self.n += 1
```

```rust
struct Counter {
    n: u32,
}

impl Counter {
    fn new() -> Counter { // no `self`: an associated function
        Counter { n: 0 }
    }
    fn get(&self) -> u32 { // reads self
        self.n
    }
    fn bump(&mut self) { // changes self
        self.n += 1;
    }
    fn finish(self) -> u32 { // takes self over; the Counter is gone after
        self.n
    }
}

fn main() {
    let mut c = Counter::new();
    c.bump();
    println!("{}", c.get());
    println!("{}", c.finish());
}
```

The three forms of `self`:

| Form | Meaning |
| --- | --- |
| `&self` | look, don't touch |
| `&mut self` | may change it |
| `self` | consume it |

Python's `self` is always the first one plus the second; Rust makes you say which. Most methods
take `&self`.

## `Type::f()` versus `value.f()`

A function in an `impl` block **without** `self` is an *associated function*, like a Python
`@staticmethod` or `@classmethod`. Call it on the type with `::`. A method **with** `self` is
called on a value with `.`:

```rust
fn main() {
    let mut s = String::new(); // associated function: on the type
    s.push_str("hi"); // method: on a value
    println!("{}", s.len()); // method
    let t = String::from("hey"); // associated function again
    println!("{t}");
}
```

`new` is just a naming convention for "constructor", not a keyword. There is no `__init__`.

## Where the book covers this

- [Functions](https://doc.rust-lang.org/rust-by-example/fn.html)
- [Methods](https://doc.rust-lang.org/rust-by-example/fn/methods.html)
- [Structures](https://doc.rust-lang.org/rust-by-example/custom_types/structs.html)
