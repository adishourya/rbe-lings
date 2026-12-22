//! Milestone 3: jobs that take different times, shared out as threads become free.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

/// `[f(0), f(1), ..., f(jobs - 1)]`, computed on up to `threads` threads.
///
/// Don't split the jobs up front. Share one `AtomicUsize` holding the next job number: each thread
/// loops, taking a number with `fetch_add(1, ..)`, until the number is `jobs` or more. A thread
/// that gets a long job simply takes fewer of them.
///
/// Each thread keeps `(job, result)` pairs and returns them. Sort them by job number at the end,
/// since the threads finish jobs in no particular order.
pub fn par_dynamic<R: Send>(jobs: usize, threads: usize, f: impl Fn(usize) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let worker = || {
        let mut done = Vec::new();
        loop {
            let job = next.fetch_add(1, Ordering::Relaxed);
            if job >= jobs {
                return done;
            }
            done.push((job, f(job)));
        }
    };
    let mut results: Vec<(usize, R)> = thread::scope(|s| {
        let handles: Vec<_> = (0..threads.clamp(1, jobs.max(1)))
            .map(|_| s.spawn(worker))
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    results.sort_unstable_by_key(|&(job, _)| job);
    results.into_iter().map(|(_, r)| r).collect()
}

/// How many steps `z = z * z + c` takes to leave the circle of radius 2, starting from 0, up to
/// `limit`. Points inside the Mandelbrot set never leave, so they cost the full `limit`. (Given.)
pub fn escape_time(re: f64, im: f64, limit: u32) -> u32 {
    let (mut x, mut y) = (0.0f64, 0.0f64);
    for step in 0..limit {
        if x * x + y * y > 4.0 {
            return step;
        }
        (x, y) = (x * x - y * y + re, 2.0 * x * y + im);
    }
    limit
}

/// The escape time of pixel `(col, row)` in a `width` x `height` picture of the region from
/// -2.2 to 0.8 (left to right) and -1.2 to 1.2 (top to bottom). (Given.)
pub fn pixel(col: usize, row: usize, width: usize, height: usize, limit: u32) -> u32 {
    let re = -2.2 + 3.0 * (col as f64 + 0.5) / width as f64;
    let im = -1.2 + 2.4 * (row as f64 + 0.5) / height as f64;
    escape_time(re, im, limit)
}

/// The Mandelbrot set as `width * height` escape times, row by row. Each row is one job for
/// [`par_dynamic`]: rows through the middle of the set take far longer than rows at the edge.
pub fn mandelbrot(width: usize, height: usize, limit: u32, threads: usize) -> Vec<u32> {
    let rows = par_dynamic(height, threads, |row| {
        (0..width)
            .map(|col| pixel(col, row, width, height, limit))
            .collect::<Vec<u32>>()
    });
    rows.concat()
}
