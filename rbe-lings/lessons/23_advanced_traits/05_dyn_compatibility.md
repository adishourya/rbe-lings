# Dyn compatibility

Not every trait can be turned into a `dyn Trait`. The ones that can are called **dyn
compatible** (older docs and error messages say *object safe*). When a trait isn't, you get:

```text
error[E0038]: the trait `Shape` is not dyn compatible
  ...because method `scaled` references the `Self` type in its return type
```

The rules follow straight from the previous lesson: a `dyn Trait` is a data pointer plus *one*
vtable of function pointers, and the concrete type is forgotten. Whatever a method needs that a
single, already-compiled function pointer can't provide, breaks it.

## What breaks it

**Generic methods.** `fn visit<V: Visitor>(&self, v: V)` isn't one function, it's a family:
one copy per `V`, made on demand. A vtable is built once, when the type is coerced to `dyn`,
and can't hold infinitely many copies.

**`Self` in arguments or return types (by value).** `fn clone_me(&self) -> Self` or
`fn merge(&self, other: Self)`: through a `dyn Trait` nobody knows what `Self` is, so nobody
knows how big the return value is or whether the argument has the right type.

**Associated functions without a receiver.** `fn new() -> Self` or `fn name() -> &'static str`
have no `self` to find the vtable through.

**Associated consts, and GATs.** A vtable holds functions, not constants or type families.

**`Self: Sized` as a supertrait.** `dyn Trait` is unsized, so `trait T: Sized` can never be a
`dyn T`. (`Clone` requires `Sized`, which is why `dyn Clone` doesn't exist.)

What's fine: `&self`, `&mut self`, `self: Box<Self>`, `self: Rc<Self>`, `self: Pin<&mut Self>`,
any non-generic argument and return types, and `Self` behind a reference that is the receiver.

## The escape hatch: `where Self: Sized`

A method with a `where Self: Sized` bound is simply *left out of the vtable*. The trait stays
dyn compatible; the method just can't be called through `dyn`.

```rust
trait Shape {
    fn area(&self) -> f64;

    // Excluded from the vtable: callable on concrete types only.
    fn scaled(&self, k: f64) -> Self
    where
        Self: Sized;

    fn new_unit() -> Self
    where
        Self: Sized;
}

#[derive(Debug)]
struct Square(f64);

impl Shape for Square {
    fn area(&self) -> f64 { self.0 * self.0 }
    fn scaled(&self, k: f64) -> Self { Square(self.0 * k) }
    fn new_unit() -> Self { Square(1.0) }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(2.0)), Box::new(Square::new_unit())];
    let total: f64 = shapes.iter().map(|s| s.area()).sum();
    println!("{total}");
    println!("{:?}", Square(1.5).scaled(2.0)); // fine on the concrete type
    // shapes[0].scaled(2.0); // error: the `scaled` method cannot be invoked on a trait object
}
```

This is how `Iterator` gets away with dozens of generic adapters (`map<B, F>`, `filter<P>`)
while `Box<dyn Iterator<Item = u32>>` still works: every generic method has
`where Self: Sized`, and only `next` (and a few others) are in the vtable.

## Making a generic method dyn-friendly

Often the generic parameter can be swapped for a trait object itself:

```rust,ignore
fn visit<V: Visitor>(&self, v: &mut V);      // not dyn compatible
fn visit(&self, v: &mut dyn Visitor);        // dyn compatible: one function in the vtable
```

And `Self` in return position can often become a box: `fn clone_box(&self) -> Box<dyn Shape>`.
That's the standard workaround for `dyn Clone`:

```rust,ignore
trait Shape {
    fn clone_box(&self) -> Box<dyn Shape>;
}
impl<T: Clone + Shape + 'static> ... // implement clone_box once for all Clone shapes
impl Clone for Box<dyn Shape> {
    fn clone(&self) -> Self { self.clone_box() }
}
```

## Splitting a trait in two

When a trait needs a generic method for ergonomics *and* must be usable as `dyn`, split it:
a dyn-compatible core trait, and an extension trait with the generic conveniences, implemented
for everything that implements the core (a *blanket impl*, next lesson). `serde` and
`erased-serde`, and `std::io::Write` with its `write_fmt` helper, all play variations of this.

## Traps

- **`dyn Trait` itself implements `Trait`**, automatically, for dyn compatible traits. So a
  `fn total<S: Shape + ?Sized>(s: &S)` accepts both `&Square` and `&dyn Shape`. Forget the
  `?Sized` and `&dyn Shape` is rejected: generic parameters are `Sized` by default.
- **Changing a trait can break it for downstream users.** Adding a generic method without
  `where Self: Sized` to a published trait makes every `dyn YourTrait` in the world stop
  compiling. Library authors treat dyn compatibility as part of the API.
- The rules are checked where `dyn Trait` is *used*, so you may only find out when someone tries.

### See also

- The Reference: [Dyn compatibility](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)
- [Error E0038](https://doc.rust-lang.org/error_codes/E0038.html), which lists every rule with an example
- [`Iterator`'s source](https://doc.rust-lang.org/src/core/iter/traits/iterator.rs.html), for `where Self: Sized` in practice
