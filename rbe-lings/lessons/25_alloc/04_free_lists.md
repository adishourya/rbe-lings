# Size classes and free lists

Arenas free everything at once. A general allocator must free blocks one at a time, in any
order, and reuse that memory for later requests. The classic way to make that fast for small
blocks is **size classes** with **free lists**.

## Size classes

Instead of serving exactly the bytes requested, round every request up to one of a few sizes.
Here: 16, 32, 64, 128, 256, 512, 1024 and 2048 bytes, the `SIZE_CLASSES`. A 24-byte request gets
a 32-byte block; a 2049-byte request is too big for this allocator (the next milestone handles it).

Rounding wastes some memory (up to half a block, *internal fragmentation*), but it buys a lot:
all blocks of one class are interchangeable. Any freed 64-byte block can serve any later request
that rounds to 64. No searching, no splitting.

Alignment comes for free too. Carve every block of class `c` at an address that is a multiple of
its size `c`. Since sizes and alignments are powers of two, a block of size `c` then satisfies any
alignment up to `c`. So the class must be big enough for both: the smallest class `>= max(size, align)`.

```rust
const SIZE_CLASSES: [usize; 8] = [16, 32, 64, 128, 256, 512, 1024, 2048];

fn class_of(size: usize, align: usize) -> Option<usize> {
    let need = size.max(align);
    SIZE_CLASSES.iter().position(|&c| c >= need)
}

fn main() {
    assert_eq!(class_of(24, 8), Some(1));  // 32 bytes
    assert_eq!(class_of(8, 64), Some(2));  // small, but 64-aligned: needs the 64 class
    assert_eq!(class_of(3000, 8), None);
    println!("ok");
}
```

The region itself is aligned to 2048, the largest class, so "offset is a multiple of `c`" and
"address is a multiple of `c`" mean the same thing.

## Free lists, stored in the free blocks

Each class has a **free list**: a singly linked list of its freed blocks. Where do the list nodes
live? In the free blocks themselves. A freed block is at least 16 bytes that nobody is using, so
its first 8 bytes can hold a pointer to the next free block. This is an *intrusive* list: it costs
no memory at all, just one head pointer per class.

```text
free[2] ──► [next ─┼── 56 unused bytes]    [next = null ─ 56 bytes]
                   └──────────────────────► ^
```

- `dealloc(p)`: write the current head into `*p`, make `p` the head. Two stores.
- `alloc`: if the list isn't empty, pop the head: read the next pointer out of it. Otherwise carve
  a fresh block from the region with a bump offset (`carved`), rounded up to the class size.

Freed blocks are reused **last in, first out**: the most recently freed block comes back first.
That block is likely still in the CPU cache, which is part of why this design is fast.

```rust
fn main() {
    // A free list over a little buffer of 16-byte blocks, with pointers stored inside it.
    let mut buf = vec![0u128; 4]; // u128: 16-byte blocks, 16-aligned
    let base = buf.as_mut_ptr().cast::<u8>();
    let mut head: *mut u8 = std::ptr::null_mut();
    unsafe {
        for i in 0..4 {
            let block = base.add(16 * i);
            block.cast::<*mut u8>().write(head); // push: the block remembers the old head
            head = block;
        }
        let popped = head;
        head = popped.cast::<*mut u8>().read(); // pop: follow the link
        println!("popped block {}", (popped.addr() - base.addr()) / 16); // 3: LIFO
        assert_eq!((head.addr() - base.addr()) / 16, 2);
    }
}
```

Note the provenance rule at work: the link is stored as a pointer (`*mut u8`), not a `usize`, so
reading it back gives a pointer that is still allowed to access the region.

## Traps

- **`dealloc` trusts its caller.** Nothing checks that `ptr` came from this allocator, with the
  same layout, and wasn't freed already. That's why it's an `unsafe fn` with a `# Safety` section.
  A double free puts a block on the list twice and two later `alloc`s return the same memory.
- **The layout decides the class**, on both sides. `alloc(layout)` and `dealloc(p, layout)` get the
  same layout, so they compute the same class. You never need to store a block's size.
- **Don't panic in `dealloc`.** In milestone 5 this code runs inside the global allocator, where
  unwinding is not allowed. If the layout has no class (impossible for a block we gave out), just
  return.
- **Exhaustion.** When the region is full and the class's list is empty, return `None`, even if
  other classes have free blocks. (Real allocators move memory between classes; ours keeps it simple.)

## Your task

Implement `size_class`, `SizeClasses::new`, `alloc` and `dealloc` in
`capstone/alloc/src/freelist.rs`. `carved`, `free_blocks` and `contains` are given. Besides
targeted tests, `m3_size_classes` runs 20,000 random allocations and frees against a model
(using a tiny deterministic PRNG, xorshift), fills every block with a tag byte and checks the tag
before freeing: if two live blocks ever overlap, a tag gets overwritten.

## See also

- [`pointer::read`](https://doc.rust-lang.org/std/primitive.pointer.html#method.read) and [`pointer::write`](https://doc.rust-lang.org/std/primitive.pointer.html#method.write)
- [The Rustonomicon: Working with unsafe](https://doc.rust-lang.org/nomicon/working-with-unsafe.html)
- [Clippy's `missing_safety_doc`](https://rust-lang.github.io/rust-clippy/master/index.html#missing_safety_doc): why unsafe fns get a `# Safety` section
- [Mimalloc: free list sharding in action](https://www.microsoft.com/en-us/research/publication/mimalloc-free-list-sharding-in-action/), a production allocator built on size classes
