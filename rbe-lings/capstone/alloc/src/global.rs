//! Milestone 5, part 2: `RbeAlloc`, a `GlobalAlloc` built from milestones 3–5.
//!
//! Small requests go to `SizeClasses`, bigger ones (or small ones when the small region is full)
//! to `FirstFit`, and whatever doesn't fit there to the system allocator. One spinlock protects
//! both regions, which are created lazily on the first call.
//!
//! Lesson: `lessons/25_alloc/06_global_alloc.md`.

// Until the `todo!()` bodies are written, some parameters, fields and imports are unused.
// Delete this line when you're done, so the compiler can warn you again.
#![allow(unused_variables, unused_imports, dead_code)]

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
        // TODO: lock `self.heap`; if it holds `None`, create the heap (`get_or_insert_with`);
        // call `f` on it. The guard unlocks when it goes out of scope.
        todo!()
    }
}

// SAFETY: every block we return is either fresh from one of our regions (which never hand out
// overlapping live blocks and honour the layout's size and alignment) or from `System`; each
// block is freed by the tier whose region contains it, and the lock serialises all access to the
// regions. Nothing here panics or unwinds.
unsafe impl GlobalAlloc for RbeAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // TODO: with the heap: try `small`, then `large`. Count the tier that served it in
        // `self.small` / `self.large`. If neither did, fall back to `System.alloc` and count it
        // in `self.system`.
        todo!()
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // TODO: route by *address*: `small.contains(ptr)`, `large.contains(ptr)`, else `System`.
        // Call `System.dealloc` *after* releasing the lock.
        todo!()
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // TODO: in the small region, keep the block if `size_class` doesn't change; in the large
        // region, try `FirstFit::realloc`. Otherwise (with the lock released!) `self.alloc` a new
        // block, copy `min(old size, new_size)` bytes, `self.dealloc` the old one.
        todo!()
    }
}
