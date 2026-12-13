//! Milestone 3: a size-class free-list allocator.
//!
//! Small blocks come in eight sizes, 16 to 2048 bytes. A request is rounded up to the smallest
//! class that fits it; freed blocks go onto their class's free list and are handed out again
//! before any new memory is carved from the region.

use std::alloc::Layout;
use std::ptr::{self, NonNull};

use crate::Region;

/// The block sizes, smallest first. Every block of class `c` is `SIZE_CLASSES[c]` bytes long and
/// its address is a multiple of `SIZE_CLASSES[c]`.
pub const SIZE_CLASSES: [usize; 8] = [16, 32, 64, 128, 256, 512, 1024, 2048];

/// The largest size (and alignment) `SizeClasses` serves.
pub const MAX_SMALL: usize = 2048;

/// The index of the smallest class that can hold `layout`, i.e. whose size is at least
/// `max(layout.size(), layout.align())`; `None` if that is more than [`MAX_SMALL`].
pub fn size_class(layout: Layout) -> Option<usize> {
    // Blocks are aligned to their own size, so a class big enough for the alignment is also
    // aligned enough.
    let need = layout.size().max(layout.align());
    SIZE_CLASSES.iter().position(|&class| class >= need)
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
        SizeClasses {
            // Aligning the region to the largest class makes "offset is a multiple of the class
            // size" equivalent to "address is a multiple of the class size".
            region: Region::new(capacity, MAX_SMALL),
            carved: 0,
            free: [ptr::null_mut(); SIZE_CLASSES.len()],
        }
    }

    /// A block for `layout`: the head of its class's free list if there is one (LIFO reuse),
    /// otherwise a new block carved from the region at the next multiple of the class size.
    /// `None` if the layout has no class or the region is exhausted.
    pub fn alloc(&mut self, layout: Layout) -> Option<NonNull<u8>> {
        let class = size_class(layout)?;
        let head = self.free[class];
        if !head.is_null() {
            // SAFETY: `head` is a free block of this class; `dealloc` wrote the next link into its
            // first word, which is aligned (blocks are 16-aligned).
            self.free[class] = unsafe { head.cast::<*mut u8>().read() };
            return NonNull::new(head);
        }
        let size = SIZE_CLASSES[class];
        let offset = self.carved.next_multiple_of(size);
        let end = offset.checked_add(size)?;
        if end > self.region.len() {
            return None;
        }
        self.carved = end;
        // SAFETY: end <= len, so the block is inside the region.
        NonNull::new(unsafe { self.region.start().add(offset) })
    }

    /// Returns a block to its class's free list.
    ///
    /// # Safety
    /// `ptr` must come from `self.alloc(layout)` with this same `layout` and not be freed yet.
    pub unsafe fn dealloc(&mut self, ptr: NonNull<u8>, layout: Layout) {
        let Some(class) = size_class(layout) else {
            // Can't happen for a block we handed out; ignore rather than panic, because this also
            // runs inside a global allocator, where unwinding is not allowed.
            return;
        };
        // SAFETY: the block is ours, at least 16 bytes and 16-aligned, and no longer in use, so
        // its first word may hold the link. Writing a pointer keeps its provenance.
        unsafe { ptr.as_ptr().cast::<*mut u8>().write(self.free[class]) };
        self.free[class] = ptr.as_ptr();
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
