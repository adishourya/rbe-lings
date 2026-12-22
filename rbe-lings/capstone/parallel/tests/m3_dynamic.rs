//! Milestone 3: share out uneven work. (Run with `--release -- --nocapture` to see the picture
//! and the timings.)
mod common;

use common::wait_for;
use rbe_parallel::default_threads;
use rbe_parallel::dynamic::{mandelbrot, par_dynamic, pixel};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

#[test]
fn results_come_back_in_order() {
    for jobs in [0, 1, 2, 10, 1000] {
        for threads in [1, 2, 7, 64] {
            let got = par_dynamic(jobs, threads, |i| i * i);
            let expected: Vec<usize> = (0..jobs).map(|i| i * i).collect();
            assert_eq!(got, expected, "{jobs} jobs on {threads} threads");
        }
    }
}

#[test]
fn every_job_runs_exactly_once() {
    let runs: Vec<AtomicUsize> = (0..500).map(|_| AtomicUsize::new(0)).collect();
    par_dynamic(runs.len(), 8, |i| runs[i].fetch_add(1, Ordering::SeqCst));
    assert!(runs.iter().all(|r| r.load(Ordering::SeqCst) == 1));
}

/// Job 0 refuses to finish until the other 39 have. With two threads that only works if the free
/// thread takes all of them. Splitting the jobs in half up front would leave 1 to 19 waiting
/// behind job 0.
#[test]
fn a_slow_job_does_not_hold_up_the_rest() {
    let finished = AtomicUsize::new(0);
    let ok = par_dynamic(40, 2, |i| {
        if i == 0 {
            wait_for(&finished, 39)
        } else {
            finished.fetch_add(1, Ordering::SeqCst);
            true
        }
    });
    assert!(ok[0], "jobs were stuck behind the slow one");
}

#[test]
fn the_picture_is_right() {
    let (w, h, limit) = (60, 40, 50);
    let expected: Vec<u32> = (0..h)
        .flat_map(|row| (0..w).map(move |col| pixel(col, row, w, h, limit)))
        .collect();
    assert_eq!(mandelbrot(w, h, limit, 1), expected);
    assert_eq!(mandelbrot(w, h, limit, 5), expected);
}

/// Prints the set, and how the time falls as threads are added. Speed isn't asserted.
#[test]
fn picture_and_timings() {
    let (w, h, limit) = (72, 24, 200);
    for row in mandelbrot(w, h, limit, default_threads()).chunks(w) {
        let line: String = row
            .iter()
            .map(|&t| match t {
                0..3 => ' ',
                3..6 => '.',
                6..12 => ':',
                12..200 => '+',
                _ => '#',
            })
            .collect();
        println!("{line}");
    }
    let mut base = None;
    let mut threads = 1;
    while threads <= default_threads() {
        let start = Instant::now();
        mandelbrot(600, 400, 300, threads);
        let ms = start.elapsed().as_secs_f64() * 1e3;
        let speedup = *base.get_or_insert(ms) / ms;
        println!("{threads:>3} threads: {ms:>7.1} ms  ({speedup:.1}x)");
        threads *= 2;
    }
}
