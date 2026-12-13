# A bump allocator

The fastest allocator is also the simplest. Take a buffer and an offset `next`, starting at 0. To
allocate `size` bytes: round `next` up to the alignment, hand out the bytes from there, and *bump*
`next` past them.

```text
buffer: [ used | used | pad | used ........ | free ............... ]
                                            ^ next
```

There is no `free`. Individual allocations are never returned; instead the whole arena is
`reset` at once (or dropped). That sounds limiting, but many programs allocate in phases: a
compiler pass, a frame of a game, one request of a server, one batch of a training loop. Allocate
freely during the phase, throw everything away at the end. Allocation costs one addition and one
comparison, and freeing everything costs one store.

## Interior mutability: allocating through `&self`

If `alloc` took `&mut self`, you couldn't hold one allocation while asking for the next:

```rust,ignore
let a = arena.alloc_value(1);   // borrows `arena` mutably as long as `a` lives
let b = arena.alloc_value(2);   // error: second mutable borrow
```

So `alloc` takes `&self`, and the offset lives in a [`Cell<usize>`](https://doc.rust-lang.org/std/cell/struct.Cell.html).
Every allocation is a different range of bytes, so the `&mut T`s handed out never alias. Clippy
has a lint for "`&mut` out of `&self`" (`mut_from_ref`) because it is usually a bug; here it is the
whole point, so the code allows it, with a comment saying why.

The other half of the design is `reset(&mut self)`. Resetting makes every old block available
again, so any reference into the arena would then alias new allocations. Taking `&mut self` means
the borrow checker refuses to reset while any of those references is alive. One signature, and a
whole class of use-after-free bugs is a compile error:

```rust,ignore
let x = arena.alloc_value(5).unwrap();
arena.reset();        // error[E0502]: cannot borrow `arena` as mutable because it is
println!("{x}");      //               also borrowed as immutable
```

## Aligning addresses, not offsets

The buffer itself is only guaranteed 16-aligned. If someone asks for 4096-byte alignment,
rounding the *offset* up to 4096 is wrong: offset 0 is at whatever address the buffer starts. Round
the *address* instead, then turn it back into an offset:

```rust
fn main() {
    let buf = vec![0u8; 256];
    let base = buf.as_ptr();
    let next = 3; // bytes already used
    let align = 64;

    let addr = base.addr() + next;
    let aligned = addr.next_multiple_of(align);
    let offset = aligned - base.addr();
    // Build the pointer from `base`, so it keeps base's provenance.
    let p = base.wrapping_add(offset);
    assert_eq!(p.addr() % align, 0);
    println!("padding: {} bytes, block at offset {offset}", aligned - addr);
}
```

(For real code, use `unsafe { base.add(offset) }` after checking that `offset` is in bounds;
`wrapping_add` keeps the example short.)

## Traps

- **Overflow.** `Layout` sizes go up to `isize::MAX`. `next + size` can overflow, and so can
  rounding up. Use `checked_add` and `checked_next_multiple_of`, and return `None` instead of
  panicking. The tests ask for absurd layouts.
- **A failed `alloc` must change nothing.** Compute everything first, check it fits, and only
  then store the new offset.
- **The end is exclusive.** A block that ends exactly at `capacity` fits.
- **Zero-sized requests** still need an aligned, non-null pointer. If your arithmetic is right,
  they fall out of the general case for free.
- **Nothing is dropped.** `alloc_value` writes a `T` into raw bytes; the arena never runs its
  destructor. That's fine for `u64` or `&str`, a leak for `String`. The next milestone fixes that.

## Your task

Open `capstone/alloc/src/bump.rs`. `new` and `capacity` are written; implement `used`,
`remaining`, `alloc`, `alloc_value`, `alloc_slice_copy` and `reset`. Write a `// SAFETY:` comment
on each `unsafe` block saying why it holds. The tests check alignment from 1 to 4096 bytes,
exhaustion, overflow, zero sizes, that blocks never overlap, and that `reset` starts over.

## See also

- [`Cell`](https://doc.rust-lang.org/std/cell/struct.Cell.html) and [`NonNull`](https://doc.rust-lang.org/std/ptr/struct.NonNull.html)
- [`pointer::add`](https://doc.rust-lang.org/std/primitive.pointer.html#method.add) and [`pointer::addr`](https://doc.rust-lang.org/std/primitive.pointer.html#method.addr)
- [`Layout::for_value`](https://doc.rust-lang.org/std/alloc/struct.Layout.html#method.for_value)
- The [`bumpalo`](https://docs.rs/bumpalo) crate, a production bump arena
- [Clippy: `mut_from_ref`](https://rust-lang.github.io/rust-clippy/master/index.html#mut_from_ref)
