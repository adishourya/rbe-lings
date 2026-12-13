# Raw pointers in depth

A raw pointer (`*const T` or `*mut T`) is an address plus a type, with none of a reference's
promises: it may be null, dangling, unaligned, or point at uninitialised memory, and any number
of them may alias. Creating, copying and comparing them is safe. Reading or writing through them
is `unsafe`, and the requirements are listed on each operation in `std::ptr`.

## Pointer arithmetic: `add`, `sub`, `offset`

Arithmetic counts in *elements*, not bytes: `p.add(3)` on a `*const u32` moves 12 bytes.

```rust
fn main() {
    let a = [10u32, 20, 30, 40];
    let p: *const u32 = a.as_ptr();
    unsafe {
        let third = p.add(2);          // like &a[2], but unchecked
        println!("{}", *third);         // 30
        println!("{}", *third.sub(1));  // 20
        println!("{}", third.offset_from(p)); // 2 (elements)
    }
}
```

`add`, `sub` and `offset` are `unsafe` even though they don't touch memory: the result must stay
*inside the same allocation* (or exactly one past its end). Pointing one past the end is fine,
dereferencing it is not. If you really need to compute an address that may wander off, use
`wrapping_add`, which is safe but gives you a pointer you can only dereference if it ends up back
in bounds.

## Reading and writing

- `*p` / `*p = v`: a plain read or assignment. Careful: assignment *drops* the old value at
  `*p` first, so `*p = v` on uninitialised memory drops garbage.
- `p.read()`: copies the bytes out as a `T` (a bitwise move). The value at `p` is still there;
  if `T` isn't `Copy` you now have two owners, and you must make sure only one is dropped.
- `p.write(v)`: writes without dropping the old value. The right tool for initialising memory.
- `ptr::swap`, `ptr::replace`: what they say, for possibly-overlapping or uninitialised cases.
- `read_unaligned` / `write_unaligned`: for packed or byte-buffer data. Normal `read`/`write`
  and `*p` require `p` to be aligned for `T`.

## Copying blocks

- `ptr::copy_nonoverlapping(src, dst, count)`: like C's `memcpy`. Copies `count` elements; the
  two ranges must not overlap.
- `ptr::copy(src, dst, count)`: like `memmove`. The ranges may overlap. This is what
  `Vec::insert` uses to shift the tail one slot to the right.

```rust
use std::ptr;

fn main() {
    let mut v = [1, 2, 3, 4, 5, 0];
    unsafe {
        let p = v.as_mut_ptr();
        // Shift elements 1..5 one slot right (overlapping!), then write at 1.
        ptr::copy(p.add(1), p.add(2), 4);
        p.add(1).write(99);
    }
    println!("{v:?}"); // [1, 99, 2, 3, 4, 5]
}
```

Like `read`, the copies are bitwise moves: after copying non-`Copy` values, decide which copy
is the owner and make sure the other one is never dropped.

## Provenance, in plain words

A pointer is more than a number. It also carries *provenance*: which allocation it was derived
from, and which part of it it may access. A pointer obtained from `&a[0]` may be used for `a`,
and nothing else, even if some other variable happens to sit at the address you compute. This
is why "it's just an address, I'll add the right number" is not enough, and why the compiler
may assume that writes through a pointer into array `a` don't change array `b`.

Practical rules:

- Derive pointers from the allocation you want to access, and keep doing arithmetic on *that*
  pointer. A pointer from `&v[0]` (a reference to *one element*) may only access that element;
  use `v.as_mut_ptr()` (the whole buffer) instead.
- Casting a pointer to `usize` and back loses provenance. If you must stash bits in a pointer,
  use the strict-provenance APIs (`ptr.addr()`, `ptr.with_addr(..)`, `ptr.map_addr(..)`).
- Mixing references and raw pointers to the same memory can invalidate the raw pointer: taking
  a new `&mut v` (e.g. calling `v.len()` through `&mut`, or `v.as_mut_ptr()` again) after you
  derived `p` may end `p`'s permission. Take the pointer once and use it.

## Traps

- **Off by one is UB, not a panic.** There's no bounds check. Write the in-bounds argument down
  in the `// SAFETY:` comment.
- **`*p = v` drops**; use `p.write(v)` for memory that doesn't hold a valid `T` yet.
- **`read` duplicates ownership.** `let s = p.read();` on a `*const String` gives you a second
  `String` that frees the same buffer when dropped. That's a double free unless the original is
  overwritten or forgotten.
- **`copy_nonoverlapping` with overlap is UB.** If in doubt, use `copy`.

## See also

- [`std::ptr`](https://doc.rust-lang.org/std/ptr/index.html): the module docs on safety and
  provenance are worth reading in full
- [`pointer::add`](https://doc.rust-lang.org/std/primitive.pointer.html#method.add),
  [`ptr::copy`](https://doc.rust-lang.org/std/ptr/fn.copy.html),
  [`ptr::copy_nonoverlapping`](https://doc.rust-lang.org/std/ptr/fn.copy_nonoverlapping.html)
- The Rustonomicon: [Working with uninitialised memory](https://doc.rust-lang.org/nomicon/uninitialized.html)
- [Strict provenance](https://doc.rust-lang.org/std/ptr/index.html#strict-provenance)
