//! Milestone 5, part 2: `RbeAlloc`, a `GlobalAlloc` built from milestones 3–5.
//!
//! Small requests go to `SizeClasses`, bigger ones (or small ones when the small region is full)
//! to `FirstFit`, and whatever doesn't fit there to the system allocator. One spinlock protects
//! both regions, which are created lazily on the first call.

use std::alloc::{GlobalAlloc, Layout, System};
use std::ptr::{self, NonNull};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::{FirstFit, SizeClasses, SpinLock, size_class};

/// How many allocations each tier has served (each successful `alloc`, not counting `realloc`s
/// that stay in place).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub small: usize,
    pub large: usize,
    pub system: usize,
}

struct Heap {
    small: SizeClasses,
    large: FirstFit,
}

/// A general-purpose allocator. Usable as `#[global_allocator]`:
///
/// ```ignore
/// #[global_allocator]
/// static GLOBAL: RbeAlloc = RbeAlloc::new(4 << 20, 16 << 20);
/// ```
pub struct RbeAlloc {
    /// `None` until the first call: a `static` can't allocate its regions at compile time.
    heap: SpinLock<Option<Heap>>,
    small_bytes: usize,
    large_bytes: usize,
    small: AtomicUsize,
    large: AtomicUsize,
    system: AtomicUsize,
}

impl RbeAlloc {
    /// An allocator whose small region will be `small_bytes` and large region `large_bytes`.
    /// Allocates nothing yet.
    pub const fn new(small_bytes: usize, large_bytes: usize) -> Self {
        RbeAlloc {
            heap: SpinLock::new(None),
            small_bytes,
            large_bytes,
            small: AtomicUsize::new(0),
            large: AtomicUsize::new(0),
            system: AtomicUsize::new(0),
        }
    }

    pub fn stats(&self) -> Stats {
        Stats {
            small: self.small.load(Ordering::Relaxed),
            large: self.large.load(Ordering::Relaxed),
            system: self.system.load(Ordering::Relaxed),
        }
    }

    /// Runs `f` on the heap with the lock held, creating the heap first if needed.
    ///
    /// `f` must not call back into `self` (`alloc`/`dealloc`): the lock isn't reentrant, and a
    /// thread waiting for a lock it holds spins forever.
    fn with_heap<R>(&self, f: impl FnOnce(&mut Heap) -> R) -> R {
        let mut guard = self.heap.lock();
        // The regions come from `System` directly (see `Region`), so creating them here doesn't
        // re-enter this allocator.
        let heap = guard.get_or_insert_with(|| Heap {
            small: SizeClasses::new(self.small_bytes),
            large: FirstFit::new(self.large_bytes),
        });
        f(heap)
    }
}

// SAFETY: every block we return is either fresh from one of our regions (which never hand out
// overlapping live blocks and honour the layout's size and alignment) or from `System`; each
// block is freed by the tier whose region contains it, and the lock serialises all access to the
// regions. Nothing here panics or unwinds.
unsafe impl GlobalAlloc for RbeAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let served = self.with_heap(|heap| {
            if let Some(p) = heap.small.alloc(layout) {
                return Some((p, &self.small));
            }
            heap.large.alloc(layout).map(|p| (p, &self.large))
        });
        if let Some((p, counter)) = served {
            counter.fetch_add(1, Ordering::Relaxed);
            return p.as_ptr();
        }
        // SAFETY: we pass on the caller's layout, which has a non-zero size.
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            self.system.fetch_add(1, Ordering::Relaxed);
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        let Some(nn) = NonNull::new(ptr) else { return };
        // Route by address: whoever's region contains the block owns it, whatever its size.
        let ours = self.with_heap(|heap| {
            if heap.small.contains(ptr) {
                // SAFETY: the block came from `small.alloc(layout)` (contract of `dealloc`).
                unsafe { heap.small.dealloc(nn, layout) };
                true
            } else if heap.large.contains(ptr) {
                // SAFETY: likewise for `large`.
                unsafe { heap.large.dealloc(nn, layout) };
                true
            } else {
                false
            }
        });
        if !ours {
            // SAFETY: not in our regions, so `System` allocated it, with this layout.
            unsafe { System.dealloc(ptr, layout) }
        }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: the `GlobalAlloc::realloc` contract says this layout is valid.
        let new_layout = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        let in_place = self.with_heap(|heap| {
            let nn = NonNull::new(ptr)?;
            if heap.small.contains(ptr) {
                // Same class: the block is already big enough.
                (size_class(new_layout) == size_class(layout)).then_some(ptr)
            } else if heap.large.contains(ptr) {
                // SAFETY: a live block of `large` with this layout.
                unsafe { heap.large.realloc(nn, layout, new_size) }.map(NonNull::as_ptr)
            } else {
                None
            }
        });
        if let Some(p) = in_place {
            return p;
        }
        // Move it, possibly to another tier. The lock was released above: `alloc` and `dealloc`
        // take it again.
        // SAFETY: valid layout with a non-zero size (contract of `realloc`).
        let new = unsafe { self.alloc(new_layout) };
        if !new.is_null() {
            // SAFETY: two distinct live blocks, each at least this many bytes.
            unsafe {
                ptr::copy_nonoverlapping(ptr, new, layout.size().min(new_size));
                self.dealloc(ptr, layout);
            }
        }
        new
    }
}
