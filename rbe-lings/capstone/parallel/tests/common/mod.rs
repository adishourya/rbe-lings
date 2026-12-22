//! Helpers shared by the milestone tests.
#![allow(dead_code)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// Waits until `count` reaches `target`, and says whether it did. Gives up after 5 seconds, so a
/// version that doesn't run in parallel fails its test instead of hanging.
pub fn wait_for(count: &AtomicUsize, target: usize) -> bool {
    let start = Instant::now();
    while count.load(Ordering::SeqCst) < target {
        if start.elapsed() > Duration::from_secs(5) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    true
}

/// A repeatable, uneven "photo": `n` brightness values, with many more dark pixels than bright.
pub fn photo(n: usize) -> Vec<u8> {
    let mut s = 0x9E37_79B9_7F4A_7C15u64;
    (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            let v = (s >> 56) as u32;
            (v * v / 255) as u8
        })
        .collect()
}
