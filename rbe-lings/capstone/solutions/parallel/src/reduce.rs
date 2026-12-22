//! Milestone 2: many threads, one answer.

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
    let len = chunk_len(items.len(), threads);
    let (identity, fold) = (&identity, &fold);
    thread::scope(|s| {
        let handles: Vec<_> = items
            .chunks(len)
            .map(|chunk| {
                s.spawn(move || {
                    let mut acc = identity();
                    for item in chunk {
                        fold(&mut acc, item);
                    }
                    acc
                })
            })
            .collect();
        let mut total = identity();
        for handle in handles {
            combine(&mut total, handle.join().unwrap());
        }
        total
    })
}

/// How many pixels have each brightness, 0 to 255. Every thread adds to the same 256 atomic
/// counters: correct, but the threads keep fighting over the same cache lines.
///
/// Make the counters with `[const { AtomicU64::new(0) }; 256]`, and turn them back into plain
/// numbers with `into_inner` once the scope has ended.
pub fn histogram_shared(pixels: &[u8], threads: usize) -> [u64; 256] {
    let counts = [const { AtomicU64::new(0) }; 256];
    let shared = &counts;
    thread::scope(|s| {
        for chunk in pixels.chunks(chunk_len(pixels.len(), threads)) {
            s.spawn(move || {
                for &p in chunk {
                    // Relaxed is enough: we only need each add to be indivisible. The end of the
                    // scope makes every add visible to the code after it.
                    shared[p as usize].fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    counts.map(AtomicU64::into_inner)
}

/// The same counts, but each thread fills its own private histogram and they are added up at the
/// end. Write it with [`par_reduce`].
pub fn histogram_local(pixels: &[u8], threads: usize) -> [u64; 256] {
    par_reduce(
        pixels,
        threads,
        || [0u64; 256],
        |counts, &p| counts[p as usize] += 1,
        |total, part| {
            for (t, p) in total.iter_mut().zip(part) {
                *t += p;
            }
        },
    )
}
