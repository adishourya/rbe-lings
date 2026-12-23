# What `unsafe` promises

Chapter 16 showed *what* needs `unsafe`: dereferencing raw pointers, calling `unsafe fn`s,
reading unions, accessing `static mut`, implementing `unsafe trait`s. This chapter is about what
you are *promising* when you write it, because from here on you'll build data structures that
the compiler can't check for you.

## Undefined behaviour and soundness

Safe Rust guarantees there is no *undefined behaviour* (UB): no use-after-free, no data races,
no reading uninitialised memory, no invalid values (a `bool` that is 2, a `&T` that is null).
UB is not "crashes" or "gives a wrong answer". The optimiser *assumes* it never happens, so a
program with UB can do anything, including appearing to work until a new compiler version.

`unsafe { ... }` does not switch any checks off. It unlocks five extra operations, and with them
an obligation: *you* make sure they can't cause UB. Two words describe how well you did:

- Code is **sound** if no use of its safe API, however weird, can cause UB.
- A safe function that can cause UB for some input is **unsound**, even if no current caller
  passes that input. Soundness is a property of the API, not of today's callers.

```rust
// UNSOUND: a safe function that trusts its caller.
fn first_unchecked(v: &[i32]) -> i32 {
    unsafe { *v.as_ptr() } // reads out of bounds when `v` is empty: UB
}

// Sound option 1: check, so every input is fine.
fn first(v: &[i32]) -> Option<i32> {
    if v.is_empty() { None } else { Some(unsafe { *v.as_ptr() }) }
}

// Sound option 2: pass the obligation on by making the function `unsafe`.
/// # Safety
/// `v` must not be empty.
unsafe fn first_unchecked_ok(v: &[i32]) -> i32 {
    unsafe { *v.as_ptr() }
}

fn main() {
    println!("{:?} {}", first(&[7, 8]), unsafe { first_unchecked_ok(&[7]) });
    let _ = first_unchecked; // compiles fine; that's the problem
}
```

## Invariants and the `// SAFETY:` comment

Unsafe code usually relies on *invariants*: facts about a type's fields that its methods keep
true. A `Vec` relies on "`len <= cap`, and the first `len` slots are initialised". Since any code
that can touch those fields can break the invariant, **the boundary of unsafety is the module**,
not the `unsafe` block: a safe method that sets `self.len = 100` makes a perfectly fine `unsafe`
block elsewhere unsound. That's why such fields are private.

Every `unsafe` block gets a `// SAFETY:` comment saying why each requirement of the operation
holds *here*. Every `unsafe fn` gets a `/// # Safety` doc section listing what the caller must
guarantee. Clippy can enforce both (`clippy::undocumented_unsafe_blocks`,
`clippy::missing_safety_doc`). In edition 2024, the body of an `unsafe fn` is not an unsafe
block: unsafe operations in it need their own `unsafe {}` with their own comment.

## The aliasing rules

References carry promises the optimiser relies on, and raw pointers made from them inherit those
promises:

- While a `&mut T` is live, nothing else reads or writes that memory except through it.
- While a `&T` is live, nothing writes to that memory (except inside an `UnsafeCell`).
- A reference always points to a live, aligned, valid value of its type.

So turning a raw pointer into a reference is the dangerous step: `&mut *p` creates a promise.
Creating two `&mut` to the same place, even if you never use them "at the same time", is UB.
The precise rules are still being written (the *Stacked Borrows* and *Tree Borrows* models);
the practical advice is: in unsafe code, keep working with raw pointers, and create references
only for short, clearly non-overlapping uses.

## Traps

- **"It works" proves nothing.** UB can be invisible in debug builds and break in release.
  Test unsafe code under Miri (lesson 9 of this chapter).
- **Panics are a way out of the middle of your function.** If a user callback (a `Clone`, a
  `Drop`, a closure) panics while your invariant is temporarily broken, `Drop` of your type
  will run on a broken state. Keep invariants true at every call into unknown code.
- **`unsafe` doesn't mean "fast".** Reach for it when a data structure needs it, not for
  skipping a bounds check the optimiser would remove anyway.

## See also

- The Rustonomicon: [Meet Safe and Unsafe](https://doc.rust-lang.org/nomicon/meet-safe-and-unsafe.html),
  [How safe and unsafe interact](https://doc.rust-lang.org/nomicon/safe-unsafe-meaning.html),
  [Working with unsafe](https://doc.rust-lang.org/nomicon/working-with-unsafe.html)
- The Reference: [Behavior considered undefined](https://doc.rust-lang.org/reference/behavior-considered-undefined.html)
- [`unsafe_op_in_unsafe_fn`](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-op-in-unsafe-fn.html)
  in the edition guide
