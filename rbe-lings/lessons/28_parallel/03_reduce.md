# Many threads, one answer

Often you want a single result: a total, a maximum, a count. Now the threads *do* have something in
common. This page is about combining their work without having them trip over each other.

## Fold each chunk, then combine

Counting votes works like this in real life. Every polling station counts its own ballots, and only
the station totals are sent on and added up. Nobody runs to a central blackboard for every ballot.

```rust
use std::thread;

fn main() {
    let sales = [120u64, 80, 45, 300, 15, 60, 210, 90];
    let total: u64 = thread::scope(|s| {
        let handles: Vec<_> = sales
            .chunks(3)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<u64>())) // each station
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum() // the station totals
    });
    println!("{total}"); // 920
}
```

This pattern is called *reduce*. It needs two things from the way you combine:

- **Associative**: `(a + b) + c == a + (b + c)`, because where the chunks are cut must not matter.
  Addition, max and joining strings are fine. Subtraction isn't.
- **An identity**: a starting value that changes nothing. 0 for a sum, 1 for a product, the empty
  string for joining. Every thread starts from it.

Floats are *almost* associative: `(a + b) + c` can differ from `a + (b + c)` in the last digits. So
a parallel float sum may differ slightly from the loop. That's rounding, not a bug.

## The tempting version: share the counters

A photo's *histogram* says how many pixels have each brightness from 0 to 255; cameras draw it to
warn you about over-exposure. One idea is a single array of 256 counters that every thread adds to.
Plain `u64`s won't compile (two threads, both writing), but atomics do:

```rust
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;

fn main() {
    let dark = AtomicU64::new(0);
    let counter = &dark; // `move` copies this reference into every thread
    let pixels = [3u8, 200, 14, 90, 7, 255];
    thread::scope(|s| {
        for chunk in pixels.chunks(2) {
            s.spawn(move || {
                for &p in chunk {
                    if p < 50 {
                        counter.fetch_add(1, Ordering::Relaxed); // one indivisible step
                    }
                }
            });
        }
    });
    println!("{} dark pixels", dark.into_inner()); // 3
}
```

`fetch_add` is a single step that can't be interleaved, so the count is always right. In C it's
`atomic_fetch_add` from `<stdatomic.h>`; the difference is that C also lets you forget it.

## Correct, and slower than one thread

Memory moves between cores in *cache lines* of 64 bytes (128 on some chips). To add to a counter, a
core must own its line exclusively, so sixteen cores adding to the same few lines spend their time
passing them around. On a 12-megapixel test photo, on a 16-thread laptop:

| Version | Time |
| --- | --- |
| One thread, plain loop | 3.2 ms |
| 16 threads, shared atomic counters | 37 ms |
| 16 threads, each with its own histogram | 1.1 ms |

Sixteen threads that share were more than ten times *slower* than one. The third version is
`par_reduce`: every thread fills a private `[u64; 256]`, and they are added together at the end.
Your numbers will differ; you'll measure them in this milestone.

The rule worth remembering: **share as little as possible while working, and combine at the end.**

## Your task

In `parallel/src/reduce.rs`, write `par_reduce`, then the histogram both ways. Then compare them:

```sh
cd capstone
cargo test --release -p rbe-parallel --test m2_reduce -- --nocapture
```

## Traps

- **Timing a debug build.** Without `--release` the numbers mean very little.
- **Reading atomics too early.** Read the counters after the scope has ended. Then every thread is
  done and all their adds are visible.
- **Big accumulators passed by value.** `fold` gets `&mut A` on purpose. Passing 256 counters in and
  out by value for every pixel can copy 2 KB each time.

## See also

- [`std::sync::atomic`](https://doc.rust-lang.org/std/sync/atomic/index.html)
- Mara Bos, *Rust Atomics and Locks*: [Caching](https://marabos.nl/atomics/hardware.html)
- [`Iterator::fold`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.fold)
