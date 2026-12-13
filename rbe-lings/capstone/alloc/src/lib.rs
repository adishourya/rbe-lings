//! rbe-alloc: memory allocators, built step by step.
//!
//! | milestone | module      | what                                        |
//! |-----------|-------------|---------------------------------------------|
//! | 1         | `bump`      | `BumpArena`: a bump allocator               |
//! | 2         | `typed`     | `TypedArena<T>`: values that live as long as the arena |
//! | 3         | `freelist`  | `SizeClasses`: size-class free lists         |
//! | 4         | `firstfit`  | `FirstFit`: first fit, splitting, coalescing, realloc |
//! | 5         | `spin`, `global` | `SpinLock` and `RbeAlloc: GlobalAlloc`  |

mod counting;
mod region;

pub mod bump;
pub mod firstfit;
pub mod freelist;
pub mod global;
pub mod spin;
pub mod typed;

pub use bump::BumpArena;
pub use counting::CountingAlloc;
pub use firstfit::{FirstFit, MIN_ALIGN, block_size};
pub use freelist::{MAX_SMALL, SIZE_CLASSES, SizeClasses, size_class};
pub use global::{RbeAlloc, Stats};
pub use region::Region;
pub use spin::{SpinGuard, SpinLock};
pub use typed::TypedArena;
