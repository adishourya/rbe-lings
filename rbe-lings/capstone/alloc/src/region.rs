//! Raw memory regions straight from the system allocator. Given (scaffolding, not an exercise).
//!
//! Every allocator in this crate carves its blocks out of a `Region`. A region asks
//! `std::alloc::System` directly, never the global allocator, so the same code also works *inside*
//! a `#[global_allocator]` (milestone 5) without the allocator calling itself.

use std::alloc::{GlobalAlloc, Layout, System, handle_alloc_error};
use std::ptr::NonNull;

/// An owned block of `len()` bytes aligned to `align()`, freed on drop. Its contents start out
/// uninitialized. All pointers into it should be derived from [`Region::start`] (with `add`), so
/// they carry the region's provenance.
pub struct Region {
    ptr: NonNull<u8>,
    layout: Layout,
}

impl Region {
    /// Allocates `size` bytes aligned to `align` from the system allocator.
    ///
    /// Panics if `align` is not a power of two or the size is too big for a `Layout`; aborts (via
    /// `handle_alloc_error`) if the system is out of memory. A zero-sized region owns no memory.
    pub fn new(size: usize, align: usize) -> Region {
        let layout = Layout::from_size_align(size, align).expect("Region::new: bad size or align");
        if size == 0 {
            // No memory to own: a dangling but well-aligned pointer is enough, as for `Vec::new()`.
            let ptr = NonNull::new(std::ptr::without_provenance_mut(align)).expect("align > 0");
            return Region { ptr, layout };
        }
        // SAFETY: the layout has a non-zero size.
        let raw = unsafe { System.alloc(layout) };
        let ptr = NonNull::new(raw).unwrap_or_else(|| handle_alloc_error(layout));
        Region { ptr, layout }
    }

    /// The first byte of the region.
    pub fn start(&self) -> *mut u8 {
        self.ptr.as_ptr()
    }

    /// Size in bytes.
    pub fn len(&self) -> usize {
        self.layout.size()
    }

    pub fn is_empty(&self) -> bool {
        self.layout.size() == 0
    }

    /// The alignment the region's start is guaranteed to have.
    pub fn align(&self) -> usize {
        self.layout.align()
    }

    /// Whether `p` points into the region (compares addresses only, never dereferences).
    pub fn contains(&self, p: *const u8) -> bool {
        let start = self.ptr.as_ptr().addr();
        p.addr() >= start && p.addr() - start < self.layout.size()
    }
}

impl Drop for Region {
    fn drop(&mut self) {
        if self.layout.size() != 0 {
            // SAFETY: allocated in `new` by `System` with exactly this layout.
            unsafe { System.dealloc(self.ptr.as_ptr(), self.layout) }
        }
    }
}

// SAFETY: a Region owns its memory exclusively, like a `Box<[u8]>`; sharing `&Region` only hands
// out the start address.
unsafe impl Send for Region {}
unsafe impl Sync for Region {}
