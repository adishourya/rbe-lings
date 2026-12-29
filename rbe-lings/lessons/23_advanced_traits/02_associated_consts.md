# Associated consts

Chapter 13 showed an *associated type*, `Item`: a trait says "every implementor names a type `Item`". A trait
(or a plain `impl` block) can also carry **associated constants**: a value every implementor
provides, known at compile time, reached through the type rather than through a value.

```rust
trait Shape {
    const SIDES: u32;
    const NAME: &'static str = "polygon"; // a default, like a default method

    fn describe() -> String {
        format!("a {} has {} sides", Self::NAME, Self::SIDES)
    }
}

struct Triangle;
struct Square;

impl Shape for Triangle {
    const SIDES: u32 = 3;
    const NAME: &'static str = "triangle";
}

impl Shape for Square {
    const SIDES: u32 = 4; // keeps the default NAME
}

fn total_sides<A: Shape, B: Shape>() -> u32 {
    A::SIDES + B::SIDES
}

fn main() {
    println!("{}", Triangle::describe());
    println!("{}", Square::describe());
    println!("{}", total_sides::<Triangle, Square>());
}
```

Note what's *not* there: no `&self`. `T::SIDES` is a property of the type, so generic code can
use it without having a value of `T` at hand, and the compiler substitutes the number during
monomorphisation: `A::SIDES + B::SIDES` compiles to `7`.

## Inherent associated consts

They're not only for traits. Any `impl` block can define them, and std uses this everywhere:
`u32::MAX`, `f64::EPSILON`, `char::REPLACEMENT_CHARACTER`, `Duration::ZERO`.

```rust
struct Celsius(f64);

impl Celsius {
    const FREEZING: Celsius = Celsius(0.0);
    const BOILING: Celsius = Celsius(100.0);
}

fn main() {
    println!("{} .. {}", Celsius::FREEZING.0, Celsius::BOILING.0);
}
```

Prefer them over free-standing `const`s when the constant belongs to a type: `Celsius::BOILING`
reads better than `CELSIUS_BOILING`, and it is found by `use` of the type alone.

## Where they shine

- **Type-level tables.** A `Unit` trait with `const SYMBOL: &str` and `const PER_METRE: f64`
  lets `Length<U: Unit>` print and convert itself without storing anything but the number.
- **Identity elements.** `trait Monoid { const ZERO: Self; fn combine(self, other: Self) -> Self; }`
  and one generic `fold` works for sums, products, max, string concatenation...
- **Compile-time checks.** Combined with an inline `const { ... }` block (stable since 1.79), a
  generic function can assert something about `T` that fails at *compile* time:

```rust
trait Packet {
    const SIZE: usize;
}

fn send<P: Packet>() {
    // Evaluated once per P, when `send::<P>` is instantiated. A failure is a build error.
    const { assert!(P::SIZE <= 64, "packet too large") };
    println!("sending {} bytes", P::SIZE);
}

struct Ping;
impl Packet for Ping {
    const SIZE: usize = 8;
}

fn main() {
    send::<Ping>();
}
```

## Traps

- **An associated const can't be read through a trait object.** `dyn Shape` has no
  `SIDES`: a vtable holds functions, not constants, so a trait with associated consts is
  not dyn compatible at all (more on that in the "Dyn compatibility" lesson). If you need the value
  dynamically, add a method `fn sides(&self) -> u32 { Self::SIDES }`.
- **Consts are values, not places.** Each use of `T::CONST` is a fresh copy; there's no single
  address. If you want one shared location, you want a `static`.
- **Not in array lengths of generic code (on stable).** In `fn f<T: Packet>() -> [u8; T::SIZE]`
  the length depends on a generic parameter, and that hits the same "generic parameters may
  not be used in const operations" wall as `{ N + 1 }` did. Use a const generic parameter
  instead, or a `Vec`.

### See also

- The Reference: [Associated constants](https://doc.rust-lang.org/reference/items/associated-items.html#associated-constants)
- The Reference: [Const blocks](https://doc.rust-lang.org/reference/expressions/block-expr.html#const-blocks)
- The Book: [Advanced traits](https://doc.rust-lang.org/book/ch20-02-advanced-traits.html)
