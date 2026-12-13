# Allocating by hand: `std::alloc` and `Layout`

`Box`, `Vec` and `String` get their memory from the *global allocator*. To build your own
containers you talk to it directly, through four functions in `std::alloc`:

```rust,ignore
unsafe fn alloc(layout: Layout) -> *mut u8;
unsafe fn alloc_zeroed(layout: Layout) -> *mut u8;
unsafe fn dealloc(ptr: *mut u8, layout: Layout);
unsafe fn realloc(ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8;
```

They deal in untyped bytes (`*mut u8`), and every call needs a `Layout`.

## `Layout`: size and alignment

A `Layout` is a pair: a size in bytes and an alignment (a power of two). Every type has one:
`Layout::new::<T>()` is `size_of::<T>()` and `align_of::<T>()`. For `n` values in a row there is
`Layout::array::<T>(n)`, which returns `Err` if `n * size_of::<T>()` overflows (or exceeds
`isize::MAX`, the largest allocation Rust allows).

*Alignment* means the address must be a multiple of it: a `u64` must live at an address
divisible by 8 (on most targets), a `u16` at an even address. Reading a `u64` through a
misaligned pointer is UB, even on CPUs that tolerate it. The compiler pads structs so every field
is aligned and the size is a multiple of the alignment:

```rust
use std::alloc::Layout;

#[allow(dead_code)]
struct A { a: u8, b: u32, c: u8 }      // Rust may reorder: b, a, c + 2 bytes padding

#[allow(dead_code)]
#[repr(C)]
struct B { a: u8, b: u32, c: u8 }      // C order: a, 3 pad, b, c, 3 pad

fn main() {
    println!("{:?}", Layout::new::<u64>());             // size 8, align 8
    println!("{}", size_of::<A>());                     // 8
    println!("{}", size_of::<B>());                     // 12
    println!("{:?}", Layout::array::<u32>(10).unwrap()); // size 40, align 4
    // Rounding an offset up to an alignment (align is a power of two):
    let align_up = |n: usize, align: usize| (n + align - 1) & !(align - 1);
    println!("{} {} {}", align_up(13, 8), align_up(16, 8), align_up(0, 8)); // 16 16 0
}
```

## Allocating, using, freeing

```rust
use std::alloc::{alloc, dealloc, handle_alloc_error, Layout};

fn main() {
    let layout = Layout::array::<u32>(4).unwrap();
    unsafe {
        let p = alloc(layout).cast::<u32>(); // uninitialised memory
        if p.is_null() {
            handle_alloc_error(layout);       // out of memory: abort
        }
        for i in 0..4 {
            p.add(i).write(i as u32 * 10);    // initialise with `write`
        }
        println!("{}", *p.add(3));            // 30
        dealloc(p.cast::<u8>(), layout);      // the SAME layout as `alloc`
    }
}
```

The rules (they're in the docs of each function, and break them and it's UB):

- **Never call `alloc` with a zero-sized layout.** Empty containers don't allocate at all; they
  use `NonNull::dangling()` instead.
- **A null return means failure.** Call `handle_alloc_error(layout)` (the convention in std) or
  return an error.
- **`dealloc` must get the pointer and the exact layout it was allocated with.** That's why a
  `Vec` stores its capacity: it needs it to rebuild the layout when freeing.
- **`realloc(ptr, old_layout, new_size)`** keeps the alignment of `old_layout`, copies the old
  contents, may move the block, and returns null on failure (in which case the old block is still
  valid and still yours).
- **`alloc` returns uninitialised memory.** Initialise with `write`; don't read or `*p = v`
  (which drops the garbage) first.

## Traps

- **Allocate with one layout, free with another**: UB, and often a silent heap corruption.
- **Multiply sizes with overflow checks.** `Layout::array` does it for you; `n * size_of::<T>()`
  by hand can wrap around to a small number and lead to a buffer overflow.
- **Mixing allocators.** Memory from `alloc` may be handed to `Box::from_raw` or `Vec::from_raw_parts`
  only if the layout matches what they would have used. Memory from C's `malloc` must go back to
  `free`.
- **`dealloc` doesn't drop.** Drop the values stored in the block first (`ptr::drop_in_place`),
  then free the bytes.

## See also

- [`std::alloc`](https://doc.rust-lang.org/std/alloc/index.html):
  [`alloc`](https://doc.rust-lang.org/std/alloc/fn.alloc.html),
  [`dealloc`](https://doc.rust-lang.org/std/alloc/fn.dealloc.html),
  [`realloc`](https://doc.rust-lang.org/std/alloc/fn.realloc.html),
  [`Layout`](https://doc.rust-lang.org/std/alloc/struct.Layout.html)
- The Reference: [Type layout](https://doc.rust-lang.org/reference/type-layout.html)
- The Rustonomicon: [Data layout](https://doc.rust-lang.org/nomicon/data.html) and
  [Allocating memory](https://doc.rust-lang.org/nomicon/vec/vec-alloc.html)
