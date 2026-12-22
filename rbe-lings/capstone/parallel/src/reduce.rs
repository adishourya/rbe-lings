//! Milestone 2: many threads, one answer.

// Starting point: everything you'll need is imported, and the parameters are named; delete
// this `allow` once the file is done.
#![allow(unused_imports, unused_variables)]

use crate::chunk_len;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

/// Folds every item into one value, using up to `threads` threads.
///
/// Each thread starts from `identity()` and calls `fold` on it with every item of its own chunk.
/// Then the partial results are merged, in order, with `combine`, again starting from
/// `identity()`. Both change their first argument in place: handing a big accumulator back and
/// forth by value could copy it for every item. For the answer
/// not to depend on the number of threads, `combine` must be associative and `identity()` must
/// change nothing (0 for a sum, 1 for a product, an empty `Vec` for appending).
pub fn par_reduce<T: Sync, A: Send>(
    items: &[T],
    threads: usize,
    identity: impl Fn() -> A + Sync,
    fold: impl Fn(&mut A, &T) + Sync,
    combine: impl Fn(&mut A, A),
) -> A {
    // TODO: fold each chunk on its own thread, then combine the partial results.
    todo!()
}

/// How many pixels have each brightness, 0 to 255. Every thread adds to the same 256 atomic
/// counters: correct, but the threads keep fighting over the same cache lines.
///
/// Make the counters with `[const { AtomicU64::new(0) }; 256]`, and turn them back into plain
/// numbers with `into_inner` once the scope has ended.
pub fn histogram_shared(pixels: &[u8], threads: usize) -> [u64; 256] {
    // TODO: one array of atomics, shared by every thread.
    todo!()
}

/// The same counts, but each thread fills its own private histogram and they are added up at the
/// end. Write it with [`par_reduce`].
pub fn histogram_local(pixels: &[u8], threads: usize) -> [u64; 256] {
    // TODO: call `par_reduce` with an array of 256 counts as the accumulator.
    todo!()
}
