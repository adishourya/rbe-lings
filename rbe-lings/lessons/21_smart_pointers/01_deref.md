# Deref, DerefMut and your own smart pointer

A *smart pointer* is a value that owns (or guards) some data and behaves like a reference to
it. `Box<T>`, `Rc<T>`, `String` (a smart pointer to `str`), `Vec<T>` (to `[T]`) and
`MutexGuard<T>` are all smart pointers. What makes them feel like references is two traits from
`std::ops`:

```rust,ignore
pub trait Deref {
    type Target: ?Sized;
    fn deref(&self) -> &Self::Target;
}

pub trait DerefMut: Deref {
    fn deref_mut(&mut self) -> &mut Self::Target;
}
```

`Deref` says "a `&Self` can be seen as a `&Target`". `DerefMut` adds the mutable version. The
target is an associated type, so a type has exactly one deref target.

## What the compiler does with them

When you write `*x` and `x` is not a reference, the compiler rewrites it to `*Deref::deref(&x)`
(or `*DerefMut::deref_mut(&mut x)` if you assign through it). Note the outer `*`: `deref`
returns a *reference*, so the value is never moved out of the smart pointer.

Two more places use `Deref` silently:

- **Method calls.** `x.method()` looks for `method` on `T`, `&T`, `&mut T`, then derefs and tries
  again on `Target`, and so on. That's why `my_string.len()` and `boxed_vec.push(1)` work.
- **Deref coercion.** Where a `&U` is expected and you pass a `&T` with `T: Deref<Target = U>`,
  the compiler inserts as many `deref` calls as needed. `&String` becomes `&str`,
  `&Box<Vec<i32>>` becomes `&[i32]` (two steps), `&mut Vec<T>` becomes `&mut [T]`.

Coercion only ever goes *from* a smart pointer *to* its target, and only for references. It
never turns `&T` into `T`, and `&mut T` coerces to `&U` but `&T` never to `&mut U`.

## Writing your own

Here is a pointer that counts how many times its contents were reached mutably:

```rust
use std::ops::{Deref, DerefMut};

struct Audited<T> {
    value: T,
    writes: usize,
}

impl<T> Audited<T> {
    fn new(value: T) -> Self {
        Audited { value, writes: 0 }
    }
}

impl<T> Deref for Audited<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> DerefMut for Audited<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.writes += 1;
        &mut self.value
    }
}

fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let mut name = Audited::new(String::from("ferris"));
    name.push('!');               // method call: auto-deref through DerefMut
    println!("{}", name.len());   // auto-deref through Deref
    println!("{}", shout(&name)); // &Audited<String> -> &String -> &str
    println!("writes: {}", name.writes);
}
```

## Traps

- **Method name clashes.** Methods on the smart pointer itself win over methods on the target.
  That's why `Rc::strong_count(&rc)` and `Box::leak(b)` are *associated functions*, not methods:
  a method called `strong_count` would shadow any method of that name on the target. Do the same
  in your own smart pointers.
- **Don't use `Deref` for inheritance.** Implementing `Deref<Target = Base>` on `Derived` to
  "inherit" `Base`'s methods compiles, but generic code, trait impls and `impl Trait for Base`
  don't follow it. `Deref` is for types that *are* pointers to their target.
- **`deref` must be cheap and must not fail.** It runs implicitly, all over the place. A panicking
  or slow `deref` surprises everyone.
- **`Deref` doesn't make trait bounds pass.** `fn f<T: Display>(t: T)` will not accept a
  `Audited<String>` just because `String: Display`. Coercion happens at concrete `&` sites only.

## See also

- [`std::ops::Deref`](https://doc.rust-lang.org/std/ops/trait.Deref.html) and
  [`DerefMut`](https://doc.rust-lang.org/std/ops/trait.DerefMut.html)
- The Book: [Treating smart pointers like regular references](https://doc.rust-lang.org/book/ch15-02-deref.html)
- The Reference: [Coercion types](https://doc.rust-lang.org/reference/type-coercions.html#coercion-types)
  and [method call expressions](https://doc.rust-lang.org/reference/expressions/method-call-expr.html)
