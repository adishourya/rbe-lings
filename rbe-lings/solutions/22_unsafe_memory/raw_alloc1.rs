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
        let layout = Self::layout(len);
        // SAFETY: `layout` has a non-zero size (checked above).
        let raw = unsafe { alloc_zeroed(layout) };
        // Null means out of memory. `handle_alloc_error` aborts, like `Vec` does.
        let ptr = NonNull::new(raw).unwrap_or_else(|| handle_alloc_error(layout));
        AlignedBuf { ptr, len }
    }

    fn grow(&mut self, new_len: usize) {
        assert!(new_len >= self.len);
        let old = Self::layout(self.len);
        // Build the new layout first: it checks `new_len` doesn't overflow `isize`, which
        // `realloc` requires of the rounded-up size.
        let new = Self::layout(new_len);
        // SAFETY: `ptr` was allocated with `old` (invariant), and `new_len > 0`. `realloc`
        // keeps the alignment of `old`, so the result is still 64-byte aligned.
        let raw = unsafe { realloc(self.ptr.as_ptr(), old, new_len) };
        // On failure the old block is untouched and still ours, so it's fine to abort here.
        self.ptr = NonNull::new(raw).unwrap_or_else(|| handle_alloc_error(new));
        // SAFETY: bytes `len..new_len` are inside the new block; `write_bytes` only writes.
        unsafe {
            self.ptr
                .as_ptr()
                .add(self.len)
                .write_bytes(0, new_len - self.len)
        };
        self.len = new_len;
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

impl Drop for AlignedBuf {
    fn drop(&mut self) {
        // SAFETY: `ptr` was allocated with exactly `layout(len)` (kept up to date by `grow`),
        // and nothing uses it after this. `u8` needs no drop, so freeing the bytes is all.
        unsafe { dealloc(self.ptr.as_ptr(), Self::layout(self.len)) };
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
