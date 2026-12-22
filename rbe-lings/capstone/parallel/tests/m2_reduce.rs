//! Milestone 2: combine results from many threads. (Run with `--release -- --nocapture` to see
//! the timings.)
mod common;

use common::{photo, wait_for};
use rbe_parallel::default_threads;
use rbe_parallel::reduce::{histogram_local, histogram_shared, par_reduce};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

fn count(pixels: &[u8]) -> [u64; 256] {
    let mut counts = [0; 256];
    for &p in pixels {
        counts[p as usize] += 1;
    }
    counts
}

#[test]
fn sums_and_maxima() {
    for threads in [1, 2, 3, 8, 200] {
        let xs: Vec<u64> = (1..=100).collect();
        let sum = par_reduce(&xs, threads, || 0, |a, x| *a += x, |a, b| *a += b);
        assert_eq!(sum, 5050, "sum on {threads} threads");
        let max = par_reduce(
            &xs,
            threads,
            || 0,
            |a, x| *a = *x.max(a),
            |a, b| *a = b.max(*a),
        );
        assert_eq!(max, 100, "max on {threads} threads");
    }
}

#[test]
fn nothing_to_reduce_gives_the_identity() {
    let product = par_reduce(&[], 4, || 1, |a, x: &i32| *a *= x, |a, b| *a *= b);
    assert_eq!(product, 1);
}

/// Joining strings is associative but not commutative: "ab" + "c" is fine, "c" + "ab" is not. So
/// this only works if the partial results are combined in order.
#[test]
fn partial_results_are_combined_in_order() {
    let letters: Vec<char> = ('a'..='z').collect();
    for threads in [1, 2, 5, 26] {
        let joined = par_reduce(
            &letters,
            threads,
            String::new,
            |s, c| s.push(*c),
            |a, b| a.push_str(&b),
        );
        assert_eq!(joined, "abcdefghijklmnopqrstuvwxyz", "{threads} threads");
    }
}

#[test]
fn reduce_really_runs_at_the_same_time() {
    let started = AtomicUsize::new(0);
    let met = par_reduce(
        &[(); 4],
        4,
        || true,
        |ok, _| {
            started.fetch_add(1, Ordering::SeqCst);
            *ok &= wait_for(&started, 4);
        },
        |a, b| *a &= b,
    );
    assert!(met, "the four chunks didn't run in parallel");
}

#[test]
fn both_histograms_are_right() {
    for n in [0, 1, 255, 10_007] {
        let pixels = photo(n);
        for threads in [1, 3, 8] {
            let expected = count(&pixels);
            assert_eq!(
                histogram_shared(&pixels, threads),
                expected,
                "shared, {n} pixels"
            );
            assert_eq!(
                histogram_local(&pixels, threads),
                expected,
                "local, {n} pixels"
            );
        }
    }
}

/// Prints how long each histogram takes on a 12-megapixel photo. Speed isn't asserted: it depends
/// on your computer.
#[test]
fn histograms_timed() {
    let pixels = photo(12_000_000);
    let threads = default_threads();
    let time = |name: &str, f: &dyn Fn() -> [u64; 256]| {
        let start = Instant::now();
        let counts = f();
        println!("{name:<32}{:>8.1} ms", start.elapsed().as_secs_f64() * 1e3);
        counts
    };
    let one = time("one thread", &|| count(&pixels));
    let shared = time(&format!("shared atomics, {threads} threads"), &|| {
        histogram_shared(&pixels, threads)
    });
    let local = time(&format!("own histogram, {threads} threads"), &|| {
        histogram_local(&pixels, threads)
    });
    assert!(one == shared && one == local);
}
