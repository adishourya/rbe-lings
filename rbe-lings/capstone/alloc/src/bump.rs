//! Milestone 1: a bump arena.
//!
//! The simplest allocator there is: one buffer and one offset. `alloc` rounds the offset up to the
//! requested alignment, hands out the bytes after it and moves the offset past them. Nothing is
//! ever freed on its own; `reset` frees everything at once.
//!
//! Lessons: `lessons/25_alloc/01_intro.md`, `02_bump.md`.

// Until the `todo!()` bodies are written, some parameters, fields and imports are unused.
// Delete this line when you're done, so the compiler can warn you again.
#![allow(unused_variables, unused_imports, dead_code)]

use std::alloc::Layout;
use std::cell::Cell;
use std::ptr::NonNull;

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
        // TODO
        todo!()
    }

    /// Bytes still free at the end of the buffer.
    pub fn remaining(&self) -> usize {
        // TODO
        todo!()
    }

    /// Hands out `layout.size()` bytes whose *address* is a multiple of `layout.align()`.
    ///
    /// Returns `None`, and leaves the arena unchanged, if the block (plus padding) doesn't fit,
    /// or if any of the arithmetic would overflow. Zero-sized layouts get an aligned pointer too.
    pub fn alloc(&self, layout: Layout) -> Option<NonNull<u8>> {
        // TODO: round the *address* `start + next` up to `layout.align()` (the buffer is only
        // 16-aligned), check that the block ends within the buffer, move `next` past it, and
        // return `start.add(offset)` so the pointer keeps the region's provenance. Use the
        // `checked_*` integer methods: a huge layout must give `None`, not a panic.
        todo!()
    }

    /// Moves `value` into the arena and returns a mutable reference to it.
    ///
    /// The value is never dropped (the arena only knows bytes, not types). `None` if it doesn't fit.
    #[allow(clippy::mut_from_ref)]
    pub fn alloc_value<T>(&self, value: T) -> Option<&mut T> {
        // TODO: `alloc` a `Layout::new::<T>()`, write the value into it, return a reference.
        todo!()
    }

    /// Copies `src` into the arena and returns the copy. `None` if it doesn't fit.
    #[allow(clippy::mut_from_ref)]
    pub fn alloc_slice_copy<T: Copy>(&self, src: &[T]) -> Option<&mut [T]> {
        // TODO: `Layout::for_value(src)`, then `std::ptr::copy_nonoverlapping` and
        // `std::slice::from_raw_parts_mut`.
        todo!()
    }

    /// Forgets every allocation: the next `alloc` starts at the beginning of the buffer again.
    pub fn reset(&mut self) {
        // TODO
        todo!()
    }
}
