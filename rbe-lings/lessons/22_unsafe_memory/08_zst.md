# Zero-sized types

Some types take no memory at all: `()`, empty structs (`struct Marker;`), `[u8; 0]`,
`PhantomData<T>`. They're more common in generic code than you'd think: a `HashSet<K>` is a
`HashMap<K, ()>`, and a `Vec<()>` is a perfectly good counter. Safe Rust handles them without
you noticing. Unsafe code that allocates must handle them on purpose, because several of the
tools from this chapter misbehave or become UB at size 0.

## What changes when `size_of::<T>() == 0`

- **Allocation.** `Layout::array::<T>(n)` has size 0 for any `n`, and calling `alloc` with a
  zero-size layout is UB. A ZST container must never allocate.
- **Pointers.** Every value of a ZST can live at the same address. Any non-null, aligned pointer
  is a valid pointer to a ZST, so `NonNull::dangling()` is all you need, and reading or writing
  through it is fine.
- **Pointer arithmetic.** `p.add(n)` moves by `n * 0 = 0` bytes: every slot is "at" the same
  address. Code that detects the end of a buffer by comparing two moving pointers
  (`ptr == end`) breaks, because the pointers never move. Code that counts with indices doesn't
  care.
- **Copying.** `ptr::copy` and `copy_nonoverlapping` copy zero bytes: no-ops, as they should be.
- **Dropping.** A ZST can still have a `Drop` impl (a guard type, a token), so dropping exactly
  the right number of them still matters. `drop_in_place` on a slice of ZSTs runs `Drop` once
  per element.

## MyVec with ZSTs

The plan for `MyVec<T>` when `T` is zero-sized:

- `new`: no allocation, ever. Set `cap = usize::MAX`: "infinite" room, so `push` never calls
  `grow`.
- `grow`: only reachable if `len` hits `usize::MAX`; panic with "capacity overflow".
- `Drop` (for `MyVec` and `IntoIter`): still drop the elements, but never `dealloc`: there is
  nothing to free, and the `cap` of `usize::MAX` doesn't describe a real allocation.

Everything else works unchanged: `push` writes 0 bytes at `ptr.add(len)` (which is `ptr`) and
bumps `len`; `pop` reads 0 bytes and conjures a value; `from_raw_parts` makes a slice of `len`
ZSTs at the dangling pointer; the index-based `IntoIter` counts `start..end` and never looks at
addresses.

```rust
fn main() {
    // Checking the facts above:
    println!("{}", size_of::<()>());                 // 0
    println!("{}", size_of::<[(); 1_000_000]>());    // 0
    let p = std::ptr::NonNull::<()>::dangling();
    // SAFETY: reading a ZST from any non-null, aligned pointer is fine.
    let unit: () = unsafe { p.read() };
    // SAFETY: for a ZST, `add` stays at the same address and is always "in bounds".
    let q = unsafe { p.as_ptr().add(1000) };
    println!("{:?} {}", unit, q == p.as_ptr());       // () true
    let mut v = Vec::new();
    for _ in 0..10 {
        v.push(());
    }
    println!("{} {}", v.len(), v.capacity() == usize::MAX); // 10 true
}
```

`size_of::<T>() == 0` is a constant for each `T`, so these checks cost nothing at runtime: the
compiler removes the branch for every concrete type.

## Traps

- **"It's never zero-sized in my code"** is how libraries get UB bug reports. If your container
  is generic, either support ZSTs or `assert!` against them (a panic is safe; UB is not).
- **Pointer-pair iterators** (`ptr`/`end`) need a separate counter for ZSTs; std's `slice::Iter`
  has exactly that special case.
- **`Layout::array::<T>(usize::MAX)`** for a ZST is a valid layout of size 0, so it won't catch
  your mistake for you; you have to check `size_of` yourself.
- **Alignment still matters.** A ZST like `[u64; 0]` has alignment 8: `dangling()` takes care of
  it, a hand-written `1 as *mut T` doesn't.

## See also

- The Rustonomicon: [Handling zero-sized types](https://doc.rust-lang.org/nomicon/vec/vec-zsts.html)
  and [Exotically sized types](https://doc.rust-lang.org/nomicon/exotic-sizes.html)
- [`NonNull::dangling`](https://doc.rust-lang.org/std/ptr/struct.NonNull.html#method.dangling)
- The Reference: [Type layout: size and alignment](https://doc.rust-lang.org/reference/type-layout.html#size-and-alignment)
