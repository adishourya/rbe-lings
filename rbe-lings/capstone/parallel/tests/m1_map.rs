//! Milestone 1: split a slice between threads.
mod common;

use common::{photo, wait_for};
use rbe_parallel::map::{par_map, par_update};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Lengths and thread counts that don't divide evenly, including more threads than items.
const CASES: [(usize, usize); 8] = [
    (0, 4),
    (1, 4),
    (3, 8),
    (10, 1),
    (10, 3),
    (16, 4),
    (17, 4),
    (1000, 7),
];

#[test]
fn update_brightens_every_pixel_once() {
    for (n, threads) in CASES {
        let before = photo(n);
        let mut after = before.clone();
        par_update(&mut after, threads, |p| *p = p.saturating_add(40));
        let expected: Vec<u8> = before.iter().map(|p| p.saturating_add(40)).collect();
        assert_eq!(after, expected, "{n} pixels on {threads} threads");
    }
}

#[test]
fn map_keeps_the_order() {
    for (n, threads) in CASES {
        let xs: Vec<usize> = (0..n).collect();
        let expected: Vec<String> = xs.iter().map(|x| format!("#{x}")).collect();
        let got = par_map(&xs, threads, |x| format!("#{x}"));
        assert_eq!(got, expected, "{n} items on {threads} threads");
    }
}

/// Each of the four items waits until all four have been started: only possible if four threads
/// are running at the same time.
#[test]
fn map_really_runs_at_the_same_time() {
    let started = AtomicUsize::new(0);
    let met = par_map(&[0; 4], 4, |_| {
        started.fetch_add(1, Ordering::SeqCst);
        wait_for(&started, 4)
    });
    assert_eq!(met, [true; 4], "the four chunks didn't run in parallel");
}

#[test]
fn update_really_runs_at_the_same_time() {
    let started = AtomicUsize::new(0);
    let mut met = [false; 4];
    par_update(&mut met, 4, |m| {
        started.fetch_add(1, Ordering::SeqCst);
        *m = wait_for(&started, 4);
    });
    assert_eq!(met, [true; 4], "the four chunks didn't run in parallel");
}

#[test]
fn a_panic_in_a_thread_is_not_lost() {
    let result = catch_unwind(AssertUnwindSafe(|| {
        par_map(&[1, 2, 3, 4], 2, |x| {
            assert!(*x != 3, "this panic is part of the test");
            *x
        })
    }));
    assert!(result.is_err(), "par_map hid a panic");
}
