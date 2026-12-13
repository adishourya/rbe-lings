# First fit: splitting, coalescing, realloc

Size classes stop at 2048 bytes. Big buffers (a `Vec` of 100,000 floats, a tensor) need an
allocator that can serve **any size**. The textbook answer is a free list of variable-sized
blocks, and the simplest policy for choosing one is **first fit**: walk the list, take the first
block that is big enough.

## The free list

As before, the list lives inside the free memory. Each free block starts with a header:

```rust,ignore
#[repr(C)]
struct FreeNode {
    size: usize,           // bytes in this free block
    next: *mut FreeNode,   // the next free block, at a higher address
}
```

Every block, free or used, starts at a multiple of 16 and is a multiple of 16 bytes long
(`MIN_ALIGN`, and `block_size(size)` does the rounding). So any leftover piece has room for a
16-byte `FreeNode`, and the headers are always aligned.

Three invariants make everything else simple:

1. the list is **sorted by address**;
2. free blocks **don't overlap**;
3. no two free blocks **touch**: neighbours are always merged.

## Allocation: find and split

Walk the list with two pointers, `prev` and `cur` (you need `prev` to unlink `cur`). For each free
block, the allocation goes at the first aligned address inside it:

```text
cur                aligned            aligned + size          cur + cur.size
 |---- front ------|====== block ======|-------- back ---------|
```

If `front + size <= cur.size`, it fits. Then split:

- `back > 0`: the tail becomes a new free block, with a fresh `FreeNode` at `aligned + size`.
- `front > 0`: the padding stays free. `cur` keeps its place in the list with `size = front`.
- `front == 0`: `cur` itself is used up, so unlink it: `prev.next` (or `head`) skips to the tail
  (or to `cur.next` if there is no tail).

Both `cur` and `aligned` are multiples of 16, so `front` is too: a non-zero front always has room
for its header. Read `cur`'s header *before* writing any new header, since the tail's header may
land on bytes you still need.

## Freeing: insert and coalesce

`dealloc(ptr, layout)` puts `[ptr, ptr + block_size)` back. Walk to the spot where it belongs by
address, so that `prev < ptr < cur`. Then:

- if the freed range ends exactly where `cur` starts, absorb `cur`;
- if `prev` ends exactly where the range starts, grow `prev` to cover it;
- otherwise write a new node at `ptr` and link it between them.

Without coalescing, memory slowly shatters into small pieces that can't serve big requests even
though plenty is free in total (*external fragmentation*). With it, freeing everything always
returns the allocator to a single block, which the tests check.

```rust
fn main() {
    // Coalescing in miniature: free ranges as (start, len), kept sorted and merged.
    let mut free: Vec<(usize, usize)> = vec![(0, 32), (64, 32)];
    let freed = (32, 32); // exactly between them
    let i = free.partition_point(|&(s, _)| s < freed.0);
    free.insert(i, freed);
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (s, l) in free {
        match merged.last_mut() {
            Some((ps, pl)) if *ps + *pl == s => *pl += l,
            _ => merged.push((s, l)),
        }
    }
    assert_eq!(merged, [(0, 96)]);
    println!("{merged:?}");
}
```

Your version does the same with raw `FreeNode` pointers and no `Vec` (this allocator can't
allocate!).

## realloc

`realloc(ptr, layout, new_size)` resizes a block, keeping its contents. Doing it in place, when
possible, is what makes `Vec` growth cheap:

- **Shrinking**: free the tail `[ptr + new, ptr + old)` (it may coalesce with what follows) and
  return `ptr`.
- **Growing**: if a free block starts exactly at `ptr + old` and is big enough for the extra bytes,
  take them from its front and return `ptr`.
- **Otherwise** `alloc` a new block, copy `layout.size()` bytes with `copy_nonoverlapping` (the
  two blocks are distinct, so they can't overlap), free the old block.
- If nothing fits, return `None` and leave the old block exactly as it was; the caller still
  owns it.

## Traps

- **Raw field access.** `(*prev).next = x` through a raw pointer is fine and creates no
  reference. Avoid `&mut *prev` while also holding other pointers to the same node.
- **`head` is special.** Unlinking the first node changes `self.head`, not a `next` field. The
  given helper `link(prev, next)` handles both cases.
- **First fit means lowest address.** The tests check which hole you pick.
- **Big alignments** (4096) put a big `front` in the first free block; that padding must stay
  free and merge back later.

## Your task

Implement `FirstFit::new`, `alloc`, the private `free_range`, `dealloc` and `realloc` in
`capstone/alloc/src/firstfit.rs`. The statistics (`free_bytes`, `free_block_count`,
`largest_free_block`) are given: they walk your list, so they also check its invariants. The
random test mixes allocs, frees and reallocs and checks after every step that free plus used bytes
add up to the capacity exactly.

## See also

- [`std::ptr::copy_nonoverlapping`](https://doc.rust-lang.org/std/ptr/fn.copy_nonoverlapping.html)
- [`GlobalAlloc::realloc`](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html#method.realloc), whose contract you're about to implement
- [The Rustonomicon: Implementing Vec, growing](https://doc.rust-lang.org/nomicon/vec/vec-alloc.html)
- [OSTEP, chapter 17: Free-space management](https://pages.cs.wisc.edu/~remzi/OSTEP/vm-freespace.pdf)
