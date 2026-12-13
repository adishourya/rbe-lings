//! Milestone 4: a first-fit allocator with splitting, coalescing and realloc.
//!
//! The free memory is a linked list of free blocks, sorted by address, stored inside the free
//! blocks themselves. `alloc` takes the first block that fits and splits off what it doesn't need;
//! `dealloc` puts the block back and merges it with free neighbours.
//!
//! Lesson: `lessons/25_alloc/05_first_fit.md`.

// Until the `todo!()` bodies are written, some parameters, fields and imports are unused.
// Delete this line when you're done, so the compiler can warn you again.
#![allow(unused_variables, unused_imports, dead_code)]

use std::alloc::Layout;
use std::ptr::{self, NonNull};

use crate::Region;

/// Every block (free or used) starts at a multiple of 16 and is a multiple of 16 bytes long, so
/// any leftover piece is big enough to hold a [`FreeNode`].
pub const MIN_ALIGN: usize = 16;

/// The bytes a request of `size` bytes really occupies: `max(size, 1)` rounded up to a multiple
/// of [`MIN_ALIGN`]. `None` on overflow.
pub fn block_size(size: usize) -> Option<usize> {
    size.max(1).checked_next_multiple_of(MIN_ALIGN)
}

/// The header written at the start of every free block.
#[repr(C)]
struct FreeNode {
    /// Size of this free block in bytes (a multiple of 16).
    size: usize,
    /// The next free block, at a higher address; null at the end.
    next: *mut FreeNode,
}

/// A first-fit allocator over a fixed region.
pub struct FirstFit {
    region: Region,
    /// The free block with the lowest address, or null if nothing is free.
    ///
    /// Invariants: the list is sorted by address, blocks don't overlap, and no two free blocks
    /// touch (touching ones are always merged).
    head: *mut FreeNode,
}

// SAFETY: every pointer points into `region`, which this value owns exclusively.
unsafe impl Send for FirstFit {}

impl FirstFit {
    /// An allocator over a region of `capacity` bytes rounded *down* to a multiple of 16, aligned
    /// to 16, that starts out as a single free block (or no block at all if it is empty).
    pub fn new(capacity: usize) -> FirstFit {
        // TODO: a `Region` of `capacity / MIN_ALIGN * MIN_ALIGN` bytes aligned to MIN_ALIGN. If it
        // isn't empty, write one `FreeNode` covering all of it at its start and make it the head.
        todo!()
    }

    /// Makes `prev.next` (or `head`, if `prev` is null) point to `next`.
    fn link(&mut self, prev: *mut FreeNode, next: *mut FreeNode) {
        if prev.is_null() {
            self.head = next;
        } else {
            // SAFETY: `prev` is a node of our list.
            unsafe { (*prev).next = next };
        }
    }

    /// First fit: the lowest-addressed free block that can hold `block_size(layout.size())` bytes
    /// at an address that is a multiple of `max(layout.align(), 16)`.
    ///
    /// The block is split: padding before the aligned start stays free, and so does the tail
    /// after the allocation. `None` if no free block fits.
    pub fn alloc(&mut self, layout: Layout) -> Option<NonNull<u8>> {
        // TODO: walk the list keeping `prev` and `cur`. For each free block, compute the aligned
        // start inside it and the `front` padding; if `front + size` fits, split: the tail after
        // the block (if any) becomes a new node, the front (if any) stays as `cur` with a smaller
        // size, and otherwise `cur` is unlinked (see `link`).
        todo!()
    }

    /// Puts `[start, start + size)` back in the free list, merging it with the free blocks
    /// right before and after it.
    ///
    /// # Safety
    /// The range must be inside the region, 16-aligned, a multiple of 16 long, and not free.
    unsafe fn free_range(&mut self, start: *mut u8, size: usize) {
        // TODO: find `prev` and `cur` with prev < start < cur by address. Merge with `cur` if
        // `start + size == cur`, then with `prev` if `prev + prev.size == start`; otherwise write
        // a new node at `start` and link it in between.
        todo!()
    }

    /// Frees a block, coalescing it with its free neighbours.
    ///
    /// # Safety
    /// `ptr` must come from this allocator (`alloc` or `realloc`) with this same `layout`, and
    /// not be freed yet.
    pub unsafe fn dealloc(&mut self, ptr: NonNull<u8>, layout: Layout) {
        // TODO: hand the block (of `block_size(layout.size())` bytes) to `free_range`.
        todo!()
    }

    /// Resizes a block to `new_size` bytes (same alignment), keeping its contents (up to the
    /// smaller of the two sizes).
    ///
    /// - Shrinking (or same block size): in place; the freed tail goes back to the free list.
    /// - Growing: in place if the free block right after it is big enough, otherwise moves the
    ///   data to a new block and frees the old one.
    ///
    /// On `None` (no room anywhere) the old block is untouched and still allocated.
    ///
    /// # Safety
    /// As for `dealloc`; `new_size` rounded up to `layout.align()` must not overflow `isize`.
    pub unsafe fn realloc(
        &mut self,
        ptr: NonNull<u8>,
        layout: Layout,
        new_size: usize,
    ) -> Option<NonNull<u8>> {
        // TODO: shrinking: free the tail, return `ptr`. Growing: if the free block starting
        // right at the end of ours is big enough, take what you need from it and return `ptr`.
        // Otherwise `alloc` a new block, copy `layout.size()` bytes, free the old one. If
        // nothing fits, return `None` without touching the old block.
        todo!()
    }

    /// Size of the region in bytes.
    pub fn capacity(&self) -> usize {
        self.region.len()
    }

    /// Whether `p` points into this allocator's region.
    pub fn contains(&self, p: *const u8) -> bool {
        self.region.contains(p)
    }

    /// Calls `f(size)` for every free block, in address order.
    fn for_each_free(&self, mut f: impl FnMut(usize)) {
        let mut p = self.head;
        while !p.is_null() {
            // SAFETY: every node in the list is a free block written by us.
            let node = unsafe { p.read() };
            f(node.size);
            p = node.next;
        }
    }

    /// Total bytes in free blocks.
    pub fn free_bytes(&self) -> usize {
        let mut total = 0;
        self.for_each_free(|size| total += size);
        total
    }

    /// Number of free blocks. With coalescing, freeing everything brings it back to 1.
    pub fn free_block_count(&self) -> usize {
        let mut n = 0;
        self.for_each_free(|_| n += 1);
        n
    }

    /// Size of the biggest free block (0 if none).
    pub fn largest_free_block(&self) -> usize {
        let mut max = 0;
        self.for_each_free(|size| max = max.max(size));
        max
    }
}
