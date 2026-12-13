//! Milestone 1: a bump arena.
//!
//! The simplest allocator there is: one buffer and one offset. `alloc` rounds the offset up to the
//! requested alignment, hands out the bytes after it and moves the offset past them. Nothing is
//! ever freed on its own; `reset` frees everything at once.

use std::alloc::Layout;
use std::cell::Cell;
use std::ptr::{self, NonNull};

use crate::Region;

/// Alignment of the arena's own buffer. Deliberately modest: anything stricter has to be handled
/// by `alloc` itself, by padding.
const BASE_ALIGN: usize = 16;

/// A bump allocator over a fixed buffer of `capacity` bytes.
///
/// `alloc` takes `&self`: the offset lives in a `Cell`, so many allocations can be alive (and
/// borrowed) at the same time. `reset` takes `&mut self`, so the borrow checker proves that no
/// allocation is still in use when the arena is recycled.
pub struct BumpArena {
    region: Region,
    /// Offset of the first byte not yet handed out (including padding).
    next: Cell<usize>,
}

impl BumpArena {
    /// An arena with room for `capacity` bytes (padding included).
    pub fn new(capacity: usize) -> BumpArena {
        BumpArena {
            region: Region::new(capacity, BASE_ALIGN),
            next: Cell::new(0),
        }
    }

    /// Total size of the buffer in bytes.
    pub fn capacity(&self) -> usize {
        self.region.len()
    }

    /// Bytes consumed so far, including alignment padding.
    pub fn used(&self) -> usize {
        self.next.get()
    }

    /// Bytes still free at the end of the buffer.
    pub fn remaining(&self) -> usize {
        self.capacity() - self.used()
    }

    /// Hands out `layout.size()` bytes whose *address* is a multiple of `layout.align()`.
    ///
    /// Returns `None`, and leaves the arena unchanged, if the block (plus padding) doesn't fit.
    pub fn alloc(&self, layout: Layout) -> Option<NonNull<u8>> {
        let base = self.region.start();
        // Align the address, not the offset: the buffer may be less aligned than `layout` asks.
        // Arithmetic happens on plain addresses; the pointer itself is then made with `add`, so it
        // keeps the region's provenance.
        let here = base.addr().checked_add(self.next.get())?;
        let aligned = here.checked_next_multiple_of(layout.align())?;
        let offset = aligned - base.addr();
        let end = offset.checked_add(layout.size())?;
        if end > self.region.len() {
            return None;
        }
        self.next.set(end);
        // SAFETY: offset <= end <= len, so the pointer stays inside the region (or one past it,
        // for a zero-sized block at the very end).
        NonNull::new(unsafe { base.add(offset) })
    }

    /// Moves `value` into the arena and returns a mutable reference to it.
    ///
    /// The value is never dropped (the arena only knows bytes, not types). `None` if it doesn't fit.
    // Each call hands out a fresh block that no other reference points to, so returning `&mut`
    // from `&self` is sound here: it's exactly what the arena is for.
    #[allow(clippy::mut_from_ref)]
    pub fn alloc_value<T>(&self, value: T) -> Option<&mut T> {
        let p = self.alloc(Layout::new::<T>())?.cast::<T>();
        // SAFETY: the block is fresh, big enough and aligned for T; it lives as long as `&self`,
        // and `reset` (which would reuse it) needs `&mut self`.
        unsafe {
            p.as_ptr().write(value);
            Some(&mut *p.as_ptr())
        }
    }

    /// Copies `src` into the arena and returns the copy. `None` if it doesn't fit.
    #[allow(clippy::mut_from_ref)]
    pub fn alloc_slice_copy<T: Copy>(&self, src: &[T]) -> Option<&mut [T]> {
        let p = self.alloc(Layout::for_value(src))?.cast::<T>();
        // SAFETY: as in `alloc_value`; `T: Copy`, so a bitwise copy is a valid copy.
        unsafe {
            ptr::copy_nonoverlapping(src.as_ptr(), p.as_ptr(), src.len());
            Some(std::slice::from_raw_parts_mut(p.as_ptr(), src.len()))
        }
    }

    /// Forgets every allocation: the next `alloc` starts at the beginning of the buffer again.
    pub fn reset(&mut self) {
        *self.next.get_mut() = 0;
    }
}
