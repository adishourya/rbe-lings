//! rbe-parallel: parallel programming on the CPU you already have.
//!
//! Only the standard library: threads and atomics, no GPU and no other crates. Milestones:
//!
//! 1. `map.rs`: split a slice between threads (`par_update`, `par_map`).
//! 2. `reduce.rs`: combine results from many threads (`par_reduce`), and count pixels two ways.
//! 3. `dynamic.rs`: share out uneven work with an atomic counter (`par_dynamic`), and use it to
//!    render the Mandelbrot set.

pub mod dynamic;
pub mod map;
pub mod reduce;

use std::num::NonZero;

/// How many threads this computer can usefully run at once. (Given.)
pub fn default_threads() -> usize {
    std::thread::available_parallelism().map_or(1, NonZero::get)
}

/// The length of the chunks that split `len` items between at most `threads` threads: rounded up,
/// so no item is left over, and never 0, because `chunks(0)` panics. (Given.)
pub fn chunk_len(len: usize, threads: usize) -> usize {
    len.div_ceil(threads.max(1)).max(1)
}
