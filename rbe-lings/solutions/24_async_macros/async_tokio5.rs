use std::sync::Mutex;
use std::thread::{self, ThreadId};
use std::time::Duration;

// Which threads ran `slow_checksum`, so the tests can check it stayed off the async thread.
static CHECKSUM_THREADS: Mutex<Vec<ThreadId>> = Mutex::new(Vec::new());

// Blocking, CPU-heavy work (the sleep stands in for a slow syscall or a big computation).
fn slow_checksum(data: &[u8]) -> u64 {
    CHECKSUM_THREADS
        .lock()
        .unwrap()
        .push(thread::current().id());
    thread::sleep(Duration::from_millis(2));
    data.iter()
        .fold(17u64, |h, &b| h.wrapping_mul(31).wrapping_add(b as u64))
}

async fn checksum_all(inputs: Vec<Vec<u8>>) -> Vec<u64> {
    // `spawn_blocking` runs a closure on tokio's blocking-thread pool and gives back a
    // `JoinHandle`. Calling `slow_checksum` directly would freeze this worker thread: no other
    // task on it could run until it returned. Spawning all first lets them run in parallel.
    let handles: Vec<_> = inputs
        .into_iter()
        .map(|data| tokio::task::spawn_blocking(move || slow_checksum(&data)))
        .collect();
    let mut out = Vec::new();
    for h in handles {
        out.push(h.await.unwrap());
    }
    out
}

// Waits without blocking: `tokio::time::sleep` returns `Pending` and registers a timer, so
// other tasks keep running. `std::thread::sleep` here would stall the whole thread.
async fn pause(ms: u64) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

#[tokio::main]
async fn main() {
    println!(
        "{:?}",
        checksum_all(vec![b"abc".to_vec(), b"xyz".to_vec()]).await
    );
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
