//! Milestone 1: the same work on every item, split between threads.

use crate::chunk_len;
use std::thread;

/// Calls `f` on every item of `items`, using up to `threads` threads.
///
/// Split `items` with `chunks_mut(chunk_len(..))` and give each chunk to one thread of a
/// [`std::thread::scope`].
pub fn par_update<T: Send>(items: &mut [T], threads: usize, f: impl Fn(&mut T) + Sync) {
    let f = &f; // each `move` closure copies this reference, not `f` itself
    let len = chunk_len(items.len(), threads);
    thread::scope(|s| {
        for chunk in items.chunks_mut(len) {
            s.spawn(move || chunk.iter_mut().for_each(f));
        }
    });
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
    let f = &f;
    let len = chunk_len(items.len(), threads);
    thread::scope(|s| {
        let handles: Vec<_> = items
            .chunks(len)
            .map(|chunk| s.spawn(move || chunk.iter().map(f).collect::<Vec<U>>()))
            .collect();
        let mut out = Vec::with_capacity(items.len());
        for handle in handles {
            out.extend(handle.join().unwrap());
        }
        out
    })
}
