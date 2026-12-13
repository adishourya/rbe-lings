//! Milestone 3: a size-class free-list allocator.
//!
//! Small blocks come in eight sizes, 16 to 2048 bytes. A request is rounded up to the smallest
//! class that fits it; freed blocks go onto their class's free list and are handed out again
//! before any new memory is carved from the region.
//!
//! Lesson: `lessons/25_alloc/04_free_lists.md`.

// Until the `todo!()` bodies are written, some parameters, fields and imports are unused.
// Delete this line when you're done, so the compiler can warn you again.
#![allow(unused_variables, unused_imports, dead_code)]

use std::alloc::Layout;
use std::ptr::NonNull;

use crate::Region;

/// The block sizes, smallest first. Every block of class `c` is `SIZE_CLASSES[c]` bytes long and
/// its address is a multiple of `SIZE_CLASSES[c]`.
pub const SIZE_CLASSES: [usize; 8] = [16, 32, 64, 128, 256, 512, 1024, 2048];

/// The largest size (and alignment) `SizeClasses` serves.
pub const MAX_SMALL: usize = 2048;

/// The index of the smallest class that can hold `layout`, i.e. whose size is at least
/// `max(layout.size(), layout.align())`; `None` if that is more than [`MAX_SMALL`].
pub fn size_class(layout: Layout) -> Option<usize> {
    // TODO: the first class in SIZE_CLASSES that is >= max(size, align).
    todo!()
}

/// A size-class allocator over a fixed region of memory.
pub struct SizeClasses {
    region: Region,
    /// Bytes of the region carved into blocks so far (a bump offset). New blocks are carved here
    /// only when their class's free list is empty.
    carved: usize,
    /// Head of each class's free list, null when empty. A free block's first 8 bytes hold the
    /// address of the next free block of its class (an *intrusive* list: no memory of its own).
    free: [*mut u8; SIZE_CLASSES.len()],
}

// SAFETY: the raw pointers all point into `region`, which this value owns; nothing is shared
// with another `SizeClasses`.
unsafe impl Send for SizeClasses {}

impl SizeClasses {
    /// An allocator over a fresh region of `capacity` bytes, aligned to [`MAX_SMALL`], with every
    /// free list empty and nothing carved.
    pub fn new(capacity: usize) -> SizeClasses {
        // TODO: a `Region` of `capacity` bytes aligned to MAX_SMALL, nothing carved, every list
        // empty (`std::ptr::null_mut()`).
        todo!()
    }

    /// A block for `layout`: the head of its class's free list if there is one (LIFO reuse),
    /// otherwise a new block carved from the region at the next multiple of the class size.
    /// `None` if the layout has no class or the region is exhausted.
    pub fn alloc(&mut self, layout: Layout) -> Option<NonNull<u8>> {
        // TODO: find the class; pop the head of its free list if there is one (the next link
        // is the `*mut u8` stored in the block's first word); otherwise carve a block at
        // `carved.next_multiple_of(class size)`, if it fits.
        todo!()
    }

    /// Returns a block to its class's free list.
    ///
    /// # Safety
    /// `ptr` must come from `self.alloc(layout)` with this same `layout` and not be freed yet.
    pub unsafe fn dealloc(&mut self, ptr: NonNull<u8>, layout: Layout) {
        // TODO: write the current head into the block's first word, make the block the head.
        // Don't panic here (this code will run inside a global allocator): just return if the
        // layout has no class.
        todo!()
    }

    /// Size of the region in bytes.
    pub fn capacity(&self) -> usize {
        self.region.len()
    }

    /// Bytes carved from the region so far (blocks plus alignment gaps). Reusing freed blocks
    /// doesn't change it.
    pub fn carved(&self) -> usize {
        self.carved
    }

    /// Whether `p` points into this allocator's region.
    pub fn contains(&self, p: *const u8) -> bool {
        self.region.contains(p)
    }

    /// Length of the free list of class `class` (an index into [`SIZE_CLASSES`]).
    pub fn free_blocks(&self, class: usize) -> usize {
        let mut n = 0;
        let mut p = self.free[class];
        while !p.is_null() {
            n += 1;
            // SAFETY: every block on the list holds the next link in its first word.
            p = unsafe { p.cast::<*mut u8>().read() };
        }
        n
    }
}
