// GOAL
//   Practise `alloc_zeroed`, `realloc` and `dealloc` with a `Layout` that has a custom alignment;
//   handling allocation failure; freeing with exactly the layout you allocated with.
//
//   `AlignedBuf` is a zero-initialised byte buffer whose start address is a multiple of `ALIGN`
//   (64 bytes: one cache line; SIMD and GPU code often need this). A `Vec<u8>` can't promise that.
//   Invariant: `ptr` was allocated with `Self::layout(len)`, and all `len` bytes are initialised.
//
// DO
//   1. Fill in `new`: allocate `len` zeroed bytes (`len` > 0), and handle a null return.
//   2. Fill in `grow`: `realloc` to `new_len` bytes and zero the new tail (realloc leaves it
//      uninitialised).
//   3. `AlignedBuf` leaks. Implement `Drop`.
//
// RULES
//   - Leave `main` and the tests as they are.
//   - Write a `// SAFETY:` comment at each `unsafe` block of yours that says why it's right.
//     (`rbe` doesn't check this one.)
//
// PRINTS, when it's right
//   [114, 117, 115, 116, 0, 0] aligned: true
//
// `rbe` also runs the tests at the bottom of this file.

use std::alloc::{Layout, alloc_zeroed, dealloc, handle_alloc_error, realloc};
use std::ptr::NonNull;

const ALIGN: usize = 64;

struct AlignedBuf {
    ptr: NonNull<u8>,
    len: usize,
}

impl AlignedBuf {
    fn layout(len: usize) -> Layout {
        Layout::from_size_align(len, ALIGN).expect("size overflows isize")
    }

    fn new(len: usize) -> Self {
        assert!(len > 0, "zero-sized allocations are not allowed");
        todo!()
    }

    fn grow(&mut self, new_len: usize) {
        assert!(new_len >= self.len);
        todo!()
    }

    fn as_slice(&self) -> &[u8] {
        // SAFETY: invariant: `len` initialised bytes at `ptr`; `&self` keeps them alive.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    fn as_mut_slice(&mut self) -> &mut [u8] {
        // SAFETY: as above, and `&mut self` makes the access unique.
        unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}

fn main() {
    let mut b = AlignedBuf::new(4);
    b.as_mut_slice().copy_from_slice(b"rust");
    b.grow(6);
    println!(
        "{:?} aligned: {}",
        b.as_slice(),
        b.ptr.as_ptr().addr().is_multiple_of(ALIGN)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeroed_and_aligned() {
        for len in [1, 7, 64, 1000] {
            let b = AlignedBuf::new(len);
            assert_eq!(b.as_slice().len(), len);
            assert!(b.as_slice().iter().all(|&x| x == 0));
            assert_eq!(b.ptr.as_ptr() as usize % ALIGN, 0);
        }
    }

    #[test]
    fn grow_keeps_contents_and_zeroes_the_rest() {
        let mut b = AlignedBuf::new(3);
        b.as_mut_slice().copy_from_slice(&[1, 2, 3]);
        b.grow(3);
        b.grow(5);
        assert_eq!(b.as_slice(), [1, 2, 3, 0, 0]);
        b.as_mut_slice()[4] = 9;
        b.grow(100_000); // big enough that the block will likely move
        assert_eq!(b.as_slice()[..6], [1, 2, 3, 0, 9, 0]);
        assert!(b.as_slice()[6..].iter().all(|&x| x == 0));
        assert_eq!(b.ptr.as_ptr() as usize % ALIGN, 0);
    }

    #[test]
    fn many_buffers_dont_exhaust_memory() {
        // 100 MiB in total: fine if every buffer is freed, noticeable if they all leak.
        for _ in 0..100 {
            let mut b = AlignedBuf::new(1 << 20);
            b.as_mut_slice()[0] = 1;
        }
    }
}
