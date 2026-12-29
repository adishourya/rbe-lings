// GOAL
//   Practise why blocking inside async code is bad, `tokio::task::spawn_blocking` for blocking or
//   CPU-heavy work, and `tokio::time::sleep` instead of `std::thread::sleep`.
//
//   Both functions "work", but they block the thread that runs async tasks. The tests use a
//   single-threaded runtime, where that is easy to observe.
//
// DO
//   1. `checksum_all` runs the blocking work on the async thread. Move each call onto tokio's
//      blocking pool (`spawn_blocking`), starting them all before awaiting any. Return the results
//      in the order of the inputs.
//   2. `pause` blocks the thread. Make it wait asynchronously instead, for the same time.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   [602801, 625640]
//
// `rbe` also runs the tests at the bottom of this file.

use std::sync::Mutex;
use std::thread::{self, ThreadId};
use std::time::Duration;

// Which threads ran `slow_checksum`, so the tests can check it stayed off the async thread.
static CHECKSUM_THREADS: Mutex<Vec<ThreadId>> = Mutex::new(Vec::new());

// Blocking, CPU-heavy work (the sleep stands in for a slow syscall or a big computation).
fn slow_checksum(data: &[u8]) -> u64 {
    CHECKSUM_THREADS.lock().unwrap().push(thread::current().id());
    thread::sleep(Duration::from_millis(2));
    data.iter()
        .fold(17u64, |h, &b| h.wrapping_mul(31).wrapping_add(b as u64))
}

async fn checksum_all(inputs: Vec<Vec<u8>>) -> Vec<u64> {
    // TODO (1): this runs the blocking work on the async thread. Move each call onto tokio's
    // blocking pool, starting them all before awaiting any.
    inputs.iter().map(|data| slow_checksum(data)).collect()
}

// TODO (2): this blocks the thread instead of waiting asynchronously. Fix it.
async fn pause(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

#[tokio::main]
async fn main() {
    println!("{:?}", checksum_all(vec![b"abc".to_vec(), b"xyz".to_vec()]).await);
    pause(1).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    // A single-threaded runtime: every task runs on the test's own thread, which makes blocking
    // easy to see.
    fn current_thread_rt() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap()
    }

    #[test]
    fn checksums_run_on_the_blocking_pool() {
        let rt = current_thread_rt();
        let out = rt.block_on(checksum_all(vec![b"abc".to_vec(), vec![], b"abc".to_vec()]));
        assert_eq!(out.len(), 3);
        assert_eq!(out[0], out[2]);
        assert_eq!(out[1], 17);
        let me = thread::current().id();
        let threads = CHECKSUM_THREADS.lock().unwrap();
        assert_eq!(threads.len(), 3);
        assert!(
            threads.iter().all(|&t| t != me),
            "slow_checksum ran on the async thread"
        );
    }

    #[test]
    fn pauses_overlap() {
        let rt = current_thread_rt();
        let start = Instant::now();
        rt.block_on(async {
            tokio::join!(pause(50), pause(50), pause(50), pause(50));
        });
        // Four non-blocking 50 ms pauses overlap (about 50 ms); blocking ones would add up to 200.
        assert!(
            start.elapsed() < Duration::from_millis(150),
            "{:?}",
            start.elapsed()
        );
    }
}
