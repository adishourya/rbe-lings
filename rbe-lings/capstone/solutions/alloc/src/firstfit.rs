//! Milestone 4: a first-fit allocator with splitting, coalescing and realloc.
//!
//! The free memory is a linked list of free blocks, sorted by address, stored inside the free
//! blocks themselves. `alloc` takes the first block that fits and splits off what it doesn't need;
//! `dealloc` puts the block back and merges it with free neighbours.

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
        let region = Region::new(capacity / MIN_ALIGN * MIN_ALIGN, MIN_ALIGN);
        let mut ff = FirstFit {
            region,
            head: ptr::null_mut(),
        };
        if !ff.region.is_empty() {
            let node = ff.region.start().cast::<FreeNode>();
            // SAFETY: the region is at least 16 bytes and 16-aligned.
            unsafe {
                node.write(FreeNode {
                    size: ff.region.len(),
                    next: ptr::null_mut(),
                })
            };
            ff.head = node;
        }
        ff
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
        let size = block_size(layout.size())?;
        let align = layout.align().max(MIN_ALIGN);
        let mut prev: *mut FreeNode = ptr::null_mut();
        let mut cur = self.head;
        while !cur.is_null() {
            // SAFETY: every node in the list is a free block inside the region, written by us.
            let FreeNode {
                size: cur_size,
                next,
            } = unsafe { cur.read() };
            let aligned = cur.addr().checked_next_multiple_of(align)?;
            // Both addresses are multiples of 16, so `front` is too: a non-zero front padding is
            // always big enough to stay a free block.
            let front = aligned - cur.addr();
            if front.checked_add(size).is_some_and(|need| need <= cur_size) {
                let back = cur_size - front - size;
                // SAFETY: front + size <= cur_size, so the block lies inside this free block.
                let block = unsafe { cur.cast::<u8>().add(front) };
                let mut after = next;
                if back > 0 {
                    // SAFETY: the tail lies inside the free block, past the allocation; it is
                    // 16-aligned and at least 16 bytes.
                    unsafe {
                        let tail = block.add(size).cast::<FreeNode>();
                        tail.write(FreeNode { size: back, next });
                        after = tail;
                    }
                }
                if front > 0 {
                    // The padding keeps its place in the list, just smaller.
                    // SAFETY: `cur` is our node; its 16 bytes lie in the padding.
                    unsafe {
                        cur.write(FreeNode {
                            size: front,
                            next: after,
                        })
                    };
                } else {
                    self.link(prev, after);
                }
                return NonNull::new(block);
            }
            prev = cur;
            cur = next;
        }
        None
    }

    /// Puts `[start, start + size)` back in the free list, merging it with the free blocks
    /// right before and after it.
    ///
    /// # Safety
    /// The range must be inside the region, 16-aligned, a multiple of 16 long, and not free.
    unsafe fn free_range(&mut self, start: *mut u8, size: usize) {
        let mut prev: *mut FreeNode = ptr::null_mut();
        let mut cur = self.head;
        while !cur.is_null() && cur.addr() < start.addr() {
            prev = cur;
            // SAFETY: `cur` is a node of our list.
            cur = unsafe { (*cur).next };
        }
        // Now prev < start < cur, by address. Merge with `cur` first, then with `prev`.
        let mut size = size;
        let mut next = cur;
        if !cur.is_null() && start.addr() + size == cur.addr() {
            // SAFETY: `cur` is a node of our list.
            let c = unsafe { cur.read() };
            size += c.size;
            next = c.next;
        }
        // SAFETY: `prev` (if not null) is a node of our list; the range is ours to write.
        unsafe {
            if !prev.is_null() && prev.addr() + (*prev).size == start.addr() {
                (*prev).size += size;
                (*prev).next = next;
            } else {
                let node = start.cast::<FreeNode>();
                node.write(FreeNode { size, next });
                self.link(prev, node);
            }
        }
    }

    /// Frees a block, coalescing it with its free neighbours.
    ///
    /// # Safety
    /// `ptr` must come from this allocator (`alloc` or `realloc`) with this same `layout`, and
    /// not be freed yet.
    pub unsafe fn dealloc(&mut self, ptr: NonNull<u8>, layout: Layout) {
        if let Some(size) = block_size(layout.size()) {
            // SAFETY: the caller hands back a live block of exactly this size.
            unsafe { self.free_range(ptr.as_ptr(), size) }
        }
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
        let old = block_size(layout.size())?;
        let new = block_size(new_size)?;
        let p = ptr.as_ptr();
        if new <= old {
            if new < old {
                // SAFETY: the tail is part of our live block and 16-aligned.
                unsafe { self.free_range(p.add(new), old - new) };
            }
            return Some(ptr);
        }
        // Is the block right after ours free, and big enough?
        let end = p.addr() + old;
        let mut prev: *mut FreeNode = ptr::null_mut();
        let mut cur = self.head;
        while !cur.is_null() && cur.addr() < end {
            prev = cur;
            // SAFETY: `cur` is a node of our list.
            cur = unsafe { (*cur).next };
        }
        if !cur.is_null() && cur.addr() == end {
            // SAFETY: `cur` is a node of our list.
            let c = unsafe { cur.read() };
            let extra = new - old;
            if c.size >= extra {
                let after = if c.size > extra {
                    // SAFETY: the rest of the free block, 16-aligned and >= 16 bytes.
                    unsafe {
                        let rest = cur.cast::<u8>().add(extra).cast::<FreeNode>();
                        rest.write(FreeNode {
                            size: c.size - extra,
                            next: c.next,
                        });
                        rest
                    }
                } else {
                    c.next
                };
                self.link(prev, after);
                return Some(ptr);
            }
        }
        let new_layout = Layout::from_size_align(new_size, layout.align()).ok()?;
        let dst = self.alloc(new_layout)?;
        // SAFETY: `dst` is a fresh block, disjoint from the live old one and at least as big.
        unsafe {
            ptr::copy_nonoverlapping(p, dst.as_ptr(), layout.size());
            self.free_range(p, old);
        }
        Some(dst)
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
