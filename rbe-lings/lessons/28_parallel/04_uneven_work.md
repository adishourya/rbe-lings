# Uneven work

Cutting the data into equal chunks assumes that every item costs the same. Often it doesn't.
Converting a folder of videos, some take a minute and some an hour. With equal chunks, the thread
with the long ones works on alone while the others have nothing to do.

## One queue instead of many

Supermarkets with one queue per till have the same problem: you can get stuck behind a full trolley.
Banks and airports use a single queue, and whoever is free takes the next person. In code, the queue
can be just a number: the next job to hand out.

```rust
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let videos = ["intro", "lecture", "clip", "trailer", "film"];
    let next = AtomicUsize::new(0);
    thread::scope(|s| {
        for worker in 1..=2 {
            let (next, videos) = (&next, &videos);
            s.spawn(move || {
                loop {
                    let job = next.fetch_add(1, Ordering::Relaxed); // take a number
                    let Some(video) = videos.get(job) else { break }; // none left
                    println!("worker {worker} converts {video}");
                }
            });
        }
    });
}
```

`fetch_add` returns the *old* value and adds 1 in one indivisible step, so no two threads get the
same number. This is *dynamic scheduling*. OpenMP calls it `schedule(dynamic)`; Python's
`Pool.imap_unordered` does something similar.

All threads do share one atomic here, which the last page warned about. The difference is how often:
once per video, not once per pixel. If your jobs are tiny, hand them out in batches.

## Results in the right order

Threads now finish jobs in an unpredictable order. Each one keeps `(job, result)` pairs, and you
sort by job number at the end. That way the answer is the same however the threads were scheduled,
which also makes it testable.

## A picture of uneven work

The Mandelbrot set is a classic test. For each pixel you repeat `z = z * z + c` and count the steps
until `z` escapes. Outside the set that takes a few steps; inside it never happens, so you give up
at a limit. A row through the middle of the picture costs far more than a row at the edge, and you
can't tell in advance by how much.

Each row is one job. On an 8-core, 16-thread laptop:

```text
  1 threads:    60.3 ms  (1.0x)
  2 threads:    30.2 ms  (2.0x)
  4 threads:    15.3 ms  (3.9x)
  8 threads:     7.6 ms  (7.9x)
 16 threads:     4.9 ms  (12.4x)
```

Above the number of physical cores the gain shrinks: two threads on one core share its arithmetic
units.

## Your task

In `parallel/src/dynamic.rs`, write `par_dynamic` and `mandelbrot`. Then look at your picture:

```sh
cd capstone
cargo test --release -p rbe-parallel --test m3_dynamic -- --nocapture picture
```

## In real projects: rayon

You've now written the core of a parallel library. In real code you'd normally use
[rayon](https://docs.rs/rayon), as in the tensor chapter: `xs.par_iter().map(f).sum()`. It keeps a
pool of threads instead of starting new ones, and does *work stealing*: a thread that runs out takes
jobs from another's queue. Your versions work on the same principles.

## See also

-
  [`AtomicUsize::fetch_add`](https://doc.rust-lang.org/std/sync/atomic/type.AtomicUsize.html)
- [How rayon
  works](https://smallcultfollowing.com/babysteps/blog/2015/12/18/rayon-data-parallelism-in-rust/),
  by its author Niko Matsakis
- [OpenMP loop scheduling](https://www.openmp.org/spec-html/5.0/openmpsu41.html), for comparison
