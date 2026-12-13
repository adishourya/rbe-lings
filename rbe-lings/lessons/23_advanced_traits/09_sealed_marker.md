# Sealed traits, marker traits and auto traits

The last lesson of the chapter is about traits that say something about a type without
(necessarily) giving it any methods, and about controlling *who* may implement a trait.

## Marker traits

A **marker trait** has no methods; implementing it is a promise. You know several:

- `Copy`: "a bitwise copy is a valid duplicate". No methods, but the compiler changes how
  moves work for the type.
- `Eq`: "`==` is reflexive", on top of `PartialEq`. No new methods; the promise is the point,
  and `HashMap` relies on it.
- `Send` and `Sync`: thread safety (below).
- `Sized`, `Unpin`, `FusedIterator`: you've met these in this chapter.

You can write your own. A marker trait turns a convention into a bound the compiler checks:

```rust
/// Promise: the `Ord` of this type sorts it by time, oldest first.
trait Chronological: Ord {}

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Timestamp(u64);
impl Chronological for Timestamp {}

fn latest<T: Chronological>(items: Vec<T>) -> Option<T> {
    items.into_iter().max()
}

fn main() {
    println!("{:?}", latest(vec![Timestamp(5), Timestamp(9), Timestamp(1)]));
}
```

`latest::<String>` won't compile: strings have an `Ord`, but nobody promised it's
chronological.

## Auto traits: `Send`, `Sync`, `Unpin`, `UnwindSafe`

An **auto trait** is implemented *automatically* for a type when all its fields implement it.
`struct Job { name: String, data: Vec<u8> }` is `Send` because `String` and `Vec<u8>` are; add
an `Rc<u8>` field and it silently stops being `Send`.

- `Send`: the value can be moved to another thread. `Rc` isn't: two threads could bump the
  non-atomic count at once.
- `Sync`: `&T` can be shared between threads (`T: Sync` iff `&T: Send`). `Cell` and `RefCell`
  are `Send` but not `Sync`.
- Raw pointers are neither, as a conservative default: the compiler can't know what they point to.

Opting **out** on stable is done with a field that lacks the trait, usually a zero-sized
`PhantomData`:

```rust,ignore
use std::marker::PhantomData;
struct Handle {
    id: u32,
    // `*const ()` is !Send and !Sync, so Handle is too. Zero bytes at run time.
    _not_send: PhantomData<*const ()>,
}
```

Opting **in** for a type the compiler rejected (typically one holding raw pointers) is
`unsafe impl Send for MyType {}`: `unsafe` because you're vouching for something the compiler
can't check. Chapter 22 is where you'd do that.

Checking a type's auto traits at compile time is a common trick in tests:

```rust
fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

fn main() {
    assert_send::<Vec<String>>();
    assert_sync::<std::sync::Mutex<u8>>();
    // assert_send::<std::rc::Rc<u8>>(); // error[E0277]: `Rc<u8>` cannot be sent between threads safely
}
```

## Sealed traits

Sometimes you publish a trait that others may *use* (as a bound, or by calling its methods)
but must not *implement*: you want to add methods later without breaking anyone, or your code
relies on knowing every implementor (say, a `Pixel` trait for exactly `u8`, `u16` and `f32`).
Rust has no `sealed` keyword; the pattern uses a private supertrait:

```rust
mod pixels {
    mod private {
        pub trait Sealed {}
    }

    // Public trait, private supertrait: outside this module nobody can name `Sealed`,
    // so nobody can implement it, so nobody can implement `Pixel`.
    pub trait Pixel: private::Sealed + Copy {
        fn to_unit(self) -> f32;
    }

    impl private::Sealed for u8 {}
    impl Pixel for u8 {
        fn to_unit(self) -> f32 { f32::from(self) / 255.0 }
    }

    impl private::Sealed for f32 {}
    impl Pixel for f32 {
        fn to_unit(self) -> f32 { self }
    }
}

use pixels::Pixel;

fn brightness<P: Pixel>(px: &[P]) -> f32 {
    px.iter().map(|p| p.to_unit()).sum::<f32>() / px.len() as f32
}

fn main() {
    println!("{}", brightness(&[0u8, 255]));
    println!("{}", brightness(&[0.25f32, 0.75]));
}
```

Outside `pixels`, `impl Pixel for u16` fails: "the trait bound `u16: Sealed` is not satisfied",
and `Sealed` can't be implemented because its module is private. Inside the crate, the author
keeps full control. std uses the same idea (many traits are documented as "this trait is
sealed").

A lighter variant seals only some methods: give a method a parameter of a private type
(`fn internal(&self, _: private::Token)`), so outsiders can implement the trait but can't call
or override that method.

## Traps

- **Auto traits leak through `impl Trait`.** A function returning `impl Iterator` returns a type
  that is `Send` if the hidden type is, and callers can rely on that. Changing the body so the
  type stops being `Send` is a breaking change nobody sees in the signature.
- **Marker traits are promises the compiler can't check.** A safe marker trait (`Chronological`)
  can be implemented wrongly; only `unsafe trait`s make wrong impls the implementor's fault, and
  only `unsafe` code may rely on them for soundness.
- **The private module must be truly private.** `pub mod private` re-opens the seal.

### See also

- [`std::marker`](https://doc.rust-lang.org/std/marker/index.html): `Send`, `Sync`, `Copy`, `PhantomData`, `PhantomPinned`
- The Rustonomicon: [Send and Sync](https://doc.rust-lang.org/nomicon/send-and-sync.html)
- The Reference: [Auto traits](https://doc.rust-lang.org/reference/special-types-and-traits.html#auto-traits)
- The Rust API guidelines: [Sealed traits protect against downstream implementations](https://rust-lang.github.io/api-guidelines/future-proofing.html#sealed-traits-protect-against-downstream-implementations-c-sealed)
