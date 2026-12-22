//! Milestone 1: the same work on every item, split between threads.

// Starting point: everything you'll need is imported, and the parameters are named; delete
// this `allow` once the file is done.
#![allow(unused_imports, unused_variables)]

use crate::chunk_len;
use std::thread;

/// Calls `f` on every item of `items`, using up to `threads` threads.
///
/// Split `items` with `chunks_mut(chunk_len(..))` and give each chunk to one thread of a
/// [`std::thread::scope`].
pub fn par_update<T: Send>(items: &mut [T], threads: usize, f: impl Fn(&mut T) + Sync) {
    // TODO: one scoped thread per chunk, each calling `f` on its items.
    todo!()
}

/// `f` of every item, in the same order as `items`, computed on up to `threads` threads.
///
/// Spawn one thread per chunk, each returning a `Vec<U>` for its chunk. Collect the handles
/// first, then join them in order: joining inside the spawning loop would run the threads one
/// after another. If a thread panicked, panic too (`join().unwrap()`).
pub fn par_map<T: Sync, U: Send>(
    items: &[T],
    threads: usize,
    f: impl Fn(&T) -> U + Sync,
) -> Vec<U> {
    // TODO: one scoped thread per chunk, then join them in order.
    todo!()
}
