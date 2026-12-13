# Variance, PhantomData and drop check

A struct built on raw pointers has lost information the compiler normally reads off its fields:
`struct MyVec<T> { ptr: *mut T, cap: usize, len: usize }` doesn't *say* that it owns `T`s, or
how its type parameters relate to lifetimes. Three compiler analyses depend on that information:
variance, auto traits (`Send`/`Sync`, chapter 21), and drop check. `PhantomData` is how you
tell the compiler what your raw pointers mean.

## Variance

Lifetimes have a subtyping relation: `&'static str` can be used where a `&'a str` is expected,
because `'static` outlives `'a`. *Variance* says how that carries through a generic type:

- **Covariant** in `T`: if `T` can be shortened to `U`, then `F<T>` can be shortened to
  `F<U>`. `&'a T`, `Box<T>`, `Vec<T>`, `*const T`, `NonNull<T>` and `fn() -> T` are covariant.
  This is what you want almost always: a `Vec<&'static str>` should be passable to a function
  taking `Vec<&'a str>`.
- **Invariant**: no conversion either way. `&mut T`, `Cell<T>`, `UnsafeCell<T>` and `*mut T`
  are invariant in `T`. They must be: if `&mut &'static str` could become `&mut &'a str`, you
  could write a short-lived string into a place that promises `'static` ones.
- **Contravariant**: the reverse, rare: `fn(T)`.

A struct's variance is computed from its fields. So `struct MyVec<T> { ptr: *mut T, .. }` is
*invariant* in `T`, unlike `Vec<T>`, and this fails:

```rust,ignore
fn shorten<'a>(v: MyVec<&'static str>) -> MyVec<&'a str> {
    v // error: lifetime may not live long enough (MyVec is invariant)
}
```

The fix is to store `NonNull<T>` (covariant) instead of `*mut T`, as `Vec` does.

## `PhantomData<T>`: a field that is only there for the types

`PhantomData<T>` is a zero-sized type that behaves, for the compiler's analyses, as if you
stored a `T`. There are two common reasons to need it:

**1. A type or lifetime parameter that no field uses.** That's a compile error (E0392):

```rust
use std::marker::PhantomData;

// An iterator over a slice, with raw pointers. Without the PhantomData, `'a` is unused
// and the iterator could outlive the slice it points into.
struct RawIter<'a, T> {
    ptr: *const T,
    end: *const T,
    _borrow: PhantomData<&'a T>, // "acts like it holds a &'a T"
}

impl<'a, T> RawIter<'a, T> {
    fn new(s: &'a [T]) -> Self {
        let ptr = s.as_ptr();
        // SAFETY: one past the end of the slice.
        RawIter { ptr, end: unsafe { ptr.add(s.len()) }, _borrow: PhantomData }
    }
}

impl<'a, T> Iterator for RawIter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        if self.ptr == self.end {
            return None;
        }
        // SAFETY: `ptr < end`, inside a slice borrowed for 'a.
        let item = unsafe { &*self.ptr };
        self.ptr = unsafe { self.ptr.add(1) };
        Some(item)
    }
}

fn main() {
    let v = vec![1, 2, 3];
    println!("{:?}", RawIter::new(&v).collect::<Vec<_>>());
}
```

Now the borrow checker ties a `RawIter<'a, T>` to the slice: drop `v` while the iterator lives
and you get a compile error, exactly like `slice::Iter`. The same trick types handles and ids:
`struct Id<T> { raw: u32, _marker: PhantomData<T> }` makes `Id<User>` and `Id<Order>` different
types at zero cost.

**2. Ownership: "I own `T`s" for drop check.**

## Drop check

When a value with a `Drop` impl goes out of scope, the compiler must be sure that whatever the
destructor touches is still alive. For a generic `impl<T> Drop for MyVec<T>` it assumes the
destructor may *drop `T`s*, which is only correct if the compiler knows `MyVec<T>` owns `T`s.
`PhantomData<T>` in the struct says exactly that: "dropping me may drop a `T`".

In practice: std's `Vec` and `Box` (and the `NonNull`-based `MyVec` you're about to build) carry
`PhantomData<T>` for this, and it also makes them `Send`/`Sync` only when `T` is. The full rules
(including the unstable `#[may_dangle]` that std uses) are in the Rustonomicon; for your own
containers: **owning a `T` through a raw pointer means `PhantomData<T>`**.

## Which `PhantomData`?

- `PhantomData<T>`: owns a `T` (covariant, drop check, auto traits follow `T`).
- `PhantomData<&'a T>`: borrows a `T` for `'a` (covariant).
- `PhantomData<&'a mut T>`: borrows mutably (invariant in `T`).
- `PhantomData<fn() -> T>`: mentions `T` without owning it (covariant, always `Send + Sync`):
  good for typed ids.
- `PhantomData<*const ()>`: makes the type `!Send + !Sync`.

## See also

- [`std::marker::PhantomData`](https://doc.rust-lang.org/std/marker/struct.PhantomData.html)
  (the docs have a table of the variants above)
- The Rustonomicon: [Subtyping and variance](https://doc.rust-lang.org/nomicon/subtyping.html),
  [PhantomData](https://doc.rust-lang.org/nomicon/phantom-data.html),
  [Drop check](https://doc.rust-lang.org/nomicon/dropck.html)
- The Reference: [Variance](https://doc.rust-lang.org/reference/subtyping.html#variance)
