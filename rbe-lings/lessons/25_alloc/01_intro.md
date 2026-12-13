# Capstone: memory allocators

Every `Box::new`, every `Vec::push` that grows, every `String` you build asks an *allocator*
for memory. So far that has been somebody else's code. In this part of the capstone you write
your own, four times over, each one a little more general, and at the end you plug the last one in
as the `#[global_allocator]` of real programs: `Vec`, `String`, `HashMap` and threads all running
on memory you hand out.

Why bother, when the system allocator works? Because allocators are where Rust's guarantees meet
raw memory. To write one you need everything from the unsafe chapters: raw pointers, alignment,
provenance, `UnsafeCell`, atomics, and the discipline of writing down *why* each `unsafe` block is
sound. Arenas also show up everywhere in real code: compilers, game engines, parsers and
the tensor library you write next all use them for speed and simplicity.

## What an allocator is asked

Rust describes a request for memory with a [`Layout`](https://doc.rust-lang.org/std/alloc/struct.Layout.html):
a **size** in bytes and an **alignment**, a power of two. The answer must be a pointer to at least
`size` bytes, whose address is a multiple of `align`, that nobody else is using.

```rust
use std::alloc::Layout;

fn main() {
    let l = Layout::new::<u64>();
    println!("u64: size {}, align {}", l.size(), l.align());

    let l = Layout::new::<(u8, u32)>();
    println!("(u8, u32): size {}, align {}", l.size(), l.align());

    let l = Layout::array::<u16>(10).unwrap();
    println!("[u16; 10]: size {}, align {}", l.size(), l.align());

    // Any size works, but the alignment must be a power of two.
    assert!(Layout::from_size_align(100, 64).is_ok());
    assert!(Layout::from_size_align(100, 3).is_err());
}
```

Why alignment? CPUs load a `u64` fastest (and on some machines, only) from an address that is a
multiple of 8. Rust goes further: reading a `u64` through a misaligned pointer is undefined
behaviour, on every platform. So "a pointer to 8 free bytes" is not enough for a `u64`; it must
be a pointer to 8 free bytes *at a multiple of 8*.

Rounding an address up to an alignment is the one piece of arithmetic every allocator here does:

```rust
fn main() {
    let align = 8usize;
    for addr in [0usize, 1, 7, 8, 9, 15, 16] {
        // `next_multiple_of` reads well; `(addr + align - 1) & !(align - 1)` is the classic
        // bit trick that does the same for powers of two.
        let up = addr.next_multiple_of(align);
        assert_eq!(up, (addr + align - 1) & !(align - 1));
        println!("{addr:2} -> {up:2} (padding {})", up - addr);
    }
}
```

The bytes skipped over are **padding**: wasted, but unavoidable.

## Pointers carry provenance

A pointer is more than an address. Rust (and the C memory model) tracks where each pointer came
from, its *provenance*: a pointer derived from one allocation may only be used to access that
allocation. Practical rules for this part:

- Get every pointer into a region by `region_start.add(offset)` (or `byte_add`, `cast`, ...), not
  by casting an integer back to a pointer.
- Do arithmetic on addresses (`ptr.addr()`) freely; just build the final pointer from the original.
- Store pointers in memory as pointers (`ptr.cast::<*mut u8>().write(next)`), not as `usize`.

## Where the memory comes from: `Region`

You won't call the system allocator yourself. The crate gives you `rbe_alloc::Region`: an owned
block of bytes from `std::alloc::System`, with `start()`, `len()`, `contains(p)`, freed on drop.
Read `capstone/alloc/src/region.rs`; it's short. It uses `System` directly (not the global
allocator) on purpose: in milestone 5 your allocator *is* the global allocator, and must not call
itself.

## The plan

1. **Bump arena** (`bump.rs`): one region, one offset. Allocation is an addition.
2. **Typed arena** (`typed.rs`): `alloc(&self, value) -> &mut T` for a single type, growing in
   chunks, dropping every value at the end.
3. **Size classes** (`freelist.rs`): blocks of 16, 32, ... 2048 bytes, with free lists, so freed
   memory gets reused.
4. **First fit** (`firstfit.rs`): blocks of any size, split and merged, plus `realloc`.
5. **The global allocator** (`spin.rs`, `global.rs`): a spinlock around 3 and 4, implementing
   `GlobalAlloc`, running real programs.

Each milestone has a test file in `capstone/alloc/tests/`. The tutor runs it when you submit; you
can run it yourself from `capstone/`:

```text
cargo test -p rbe-alloc --test m1_bump
```

## Check yourself with Miri

[Miri](https://github.com/rust-lang/miri) is an interpreter for Rust that detects undefined
behaviour: out-of-bounds or misaligned accesses, use after free, and provenance or aliasing
violations that "work" on real hardware. Allocator code is exactly what it's for. If you have a
nightly toolchain:

```text
rustup +nightly component add miri
cargo +nightly miri test -p rbe-alloc --test m1_bump
cargo +nightly miri test -p rbe-alloc          # everything (slow; minutes, not seconds)
```

Passing the tests means your allocator behaves; passing them under Miri means it is also *sound*.

## See also

- [`std::alloc`](https://doc.rust-lang.org/std/alloc/index.html) and [`Layout`](https://doc.rust-lang.org/std/alloc/struct.Layout.html)
- [Pointer provenance in `std::ptr`](https://doc.rust-lang.org/std/ptr/index.html#provenance)
- [The Rustonomicon: Implementing Vec, Allocating memory](https://doc.rust-lang.org/nomicon/vec/vec-alloc.html)
- [The Reference: type layout](https://doc.rust-lang.org/reference/type-layout.html)
