# Variables and types

**The quirk:** variables are created with `let`, they can't change unless you say `mut`, and
every value has one fixed type, even when you don't write it.

## `let` and `mut`

```python
count = 0
count += 1          # fine
```

```rust
fn main() {
    let mut count = 0; // `mut`: this binding may change
    count += 1;
    let name = "Ada"; // no `mut`: fixed for good
    println!("{name} {count}");
}
```

Leave out `mut` and `count += 1` fails with "cannot assign twice to immutable variable".
The compiler's help line even tells you to add `mut`. Immutable by default is deliberate:
when you read `let x = ...`, you know `x` never changes further down.

## Shadowing: a new `let` with the same name

```rust
fn main() {
    let input = "42"; // a &str
    let input: i32 = input.parse().unwrap(); // a new variable, now an i32
    let input = input * 2;
    println!("{input}"); // 84
}
```

This is not mutation. Each `let` makes a **new** variable that hides the old one. Python lets
one name hold a string and then an int; Rust lets you reuse the name, but each variable keeps
one type.

## Type inference and annotations

Rust usually works out the type for you. Write it with `: Type` when it can't, or when you want
to be clear:

```rust
fn main() {
    let a = 5; // i32, the default integer
    let b = 2.5; // f64, the default float
    let c: u8 = 200; // annotated: an unsigned 8-bit integer
    let d = 10_u64; // or put the type on the literal
    let ok: bool = true;
    let letter: char = 'é'; // single quotes: one Unicode character
    println!("{a} {b} {c} {d} {ok} {letter}");
}
```

## Numbers have sizes

Python has one `int` (unbounded) and one `float`. Rust has many:

| Rust | Meaning |
| --- | --- |
| `i8` .. `i128` | signed integers |
| `u8` .. `u128` | unsigned (no negatives) |
| `usize` | index and length type |
| `f32`, `f64` | floats |

Rust never mixes them silently. `a + b` with an `i32` and an `f64` is a compile error; convert
on purpose with `a as f64 + b`. Indexes and `.len()` are `usize`, which is why you will often
see `as usize` or `as i32` in RBE.

Overflow is checked in debug builds: a `u8` holding 255 plus 1 panics instead of wrapping.

## No `None` lying around

In Python any variable might be `None`. In Rust a variable of type `i32` always holds an
`i32`. There is no null. You also can't use a variable before giving it a value:

```rust,compile_fail
fn main() {
    let x: i32;
    println!("{x}"); // error[E0381]: used binding `x` isn't initialized
}
```

When a value really may be missing, the type says so: `Option<i32>`. That gets its own lesson.

## Where the book covers this

- [Primitives](https://doc.rust-lang.org/rust-by-example/primitives.html)
- [Variable Bindings](https://doc.rust-lang.org/rust-by-example/variable_bindings.html),
  [Mutability](https://doc.rust-lang.org/rust-by-example/variable_bindings/mut.html),
  [Scope and Shadowing](https://doc.rust-lang.org/rust-by-example/variable_bindings/scope.html)
- [Types: Inference](https://doc.rust-lang.org/rust-by-example/types/inference.html),
  [Casting](https://doc.rust-lang.org/rust-by-example/types/cast.html)
