# NonNull and MaybeUninit

Two small wrapper types that every unsafe data structure in std uses. `NonNull<T>` is the raw
pointer you store in a struct; `MaybeUninit<T>` is how you talk about memory that doesn't hold a
`T` *yet*.

## `NonNull<T>`: a `*mut T` that is never null

`NonNull<T>` is a `*mut T` with one extra promise: it is not null. That's all it guarantees: it
may still dangle or be unaligned. Why use it instead of `*mut T`?

- **The niche.** Because null is impossible, `Option<NonNull<T>>` is the same size as a pointer,
  with `None` stored as null. Linked lists use `Option<NonNull<Node<T>>>` for "next".
- **Variance.** `NonNull<T>` is *covariant* in `T` (like `&T` and `*const T`), whereas `*mut T`
  is invariant. For an owning container like `Vec<T>` or `Box<T>` covariance is what you want:
  a `Vec<&'static str>` should be usable as a `Vec<&'a str>`. Lesson 5 explains this.
- **`NonNull::dangling()`**: a non-null, well-aligned pointer that points at nothing, for empty
  containers that haven't allocated yet. Never dereference it (except for zero-sized types).

```rust
use std::ptr::NonNull;

struct Node {
    value: i32,
    next: Option<NonNull<Node>>,
}

fn main() {
    // `Box::leak`/`Box::into_raw` turn a box into a pointer we manage by hand...
    let second = NonNull::from(Box::leak(Box::new(Node { value: 2, next: None })));
    let first = Node { value: 1, next: Some(second) };
    if let Some(p) = first.next {
        // SAFETY: `p` came from a live, leaked box that nothing else touches.
        println!("{} -> {}", first.value, unsafe { p.as_ref() }.value);
        // ...and `Box::from_raw` gives ownership back, so it's freed exactly once.
        // SAFETY: `p` came from `Box::leak` and is not used afterwards.
        drop(unsafe { Box::from_raw(p.as_ptr()) });
    }
    println!("{}", size_of::<Option<NonNull<Node>>>() == size_of::<*mut Node>()); // true
}
```

`NonNull::new(ptr)` returns `Option` (checking for null); `NonNull::new_unchecked` is `unsafe`;
`as_ptr()` gives the `*mut T` back; `as_ref()`/`as_mut()` make references (unsafe, with the usual
aliasing rules). Since Rust 1.80, `NonNull` also has `add`, `read`, `write` and friends directly.

## `MaybeUninit<T>`: memory that may not be a valid `T`

`let x: i32;` followed by reading `x` is a compile error. But unsafe code often needs a place for
a value before the value exists: a buffer the OS will fill, an array you'll initialise element by
element. Using `mem::uninitialized()` or `mem::zeroed()` for that is UB for most types: a
zeroed `&T`, `NonNull` or `Box` is an invalid value, and an uninitialised `bool` or `i32` is too.

`MaybeUninit<T>` is a union that is allowed to hold anything, including garbage. The compiler
makes no assumptions about its contents, and never drops them.

```rust
use std::mem::MaybeUninit;

fn squares<const N: usize>() -> [u64; N] {
    // An array of uninitialised slots: fine, nothing claims they are `u64`s yet.
    let mut arr: [MaybeUninit<u64>; N] = [const { MaybeUninit::uninit() }; N];
    for (i, slot) in arr.iter_mut().enumerate() {
        slot.write((i * i) as u64); // safe: writing never reads the old contents
    }
    // SAFETY: every slot was written above. `[MaybeUninit<u64>; N]` and `[u64; N]` have the
    // same layout, so we can reinterpret the array.
    arr.map(|slot| unsafe { slot.assume_init() })
}

fn main() {
    println!("{:?}", squares::<5>());
}
```

The key methods: `uninit()`, `write(v)` (safe, returns `&mut T`), `as_ptr()`/`as_mut_ptr()`,
and the unsafe `assume_init()` / `assume_init_read()` / `assume_init_drop()` / `assume_init_ref()`,
which require that the slot really holds a valid `T`.

## Traps

- **Panics halfway through initialisation.** If producing element 7 panics, elements 0..7 are
  initialised and must be dropped, 7..N must not. `MaybeUninit` never drops anything, so you
  leak (safe, but bad) unless you track how many are initialised and clean up. A small guard
  struct whose `Drop` drops `arr[..initialised]` is the standard fix.
- **`assume_init` on a partially initialised value is UB**, even for integers and even if you
  never "use" the garbage.
- **`&mut *slot.as_mut_ptr()` before initialisation** creates a reference to an invalid `T`: UB.
  Write through the raw pointer or use `MaybeUninit::write`.
- **`NonNull` gives no ownership.** Whether the pointee must be freed, and by whom, is your
  invariant to document and keep.

## See also

- [`std::ptr::NonNull`](https://doc.rust-lang.org/std/ptr/struct.NonNull.html)
- [`std::mem::MaybeUninit`](https://doc.rust-lang.org/std/mem/union.MaybeUninit.html): the
  docs have a worked "initialising an array element-by-element" example
- The Rustonomicon: [Unchecked uninitialized memory](https://doc.rust-lang.org/nomicon/unchecked-uninit.html)
- [Learning Rust With Entirely Too Many Linked Lists](https://rust-unofficial.github.io/too-many-lists/fifth.html)
  (an unsafe queue with raw pointers)
