use std::future::Future;
use std::time::Duration;
use tokio::sync::oneshot;
use tokio::time::sleep;

// Two halves that need each other: `a` waits for `b`'s answer while `b` waits for `a`'s
// question. Awaiting one and then the other would deadlock; they must make progress together.
async fn ping_pong() -> (u32, u32) {
    let (to_b, from_a) = oneshot::channel();
    let (to_a, from_b) = oneshot::channel();
    let a = async move {
        to_b.send(1).unwrap();
        from_b.await.unwrap() + 10
    };
    let b = async move {
        let x = from_a.await.unwrap();
        to_a.send(x + 1).unwrap();
        x * 100
    };
    // `join!` polls both futures inside the current task, so no spawning (and no `'static` or
    // `Send` requirement): concurrency without parallelism.
    tokio::join!(a, b)
}

// `Some(output)` if `fut` finishes within `limit`, `None` otherwise.
async fn with_timeout<F: Future>(fut: F, limit: Duration) -> Option<F::Output> {
    // `select!` polls every branch and takes the first to finish; the others are DROPPED, which
    // is how async code is cancelled. (`tokio::time::timeout` packages exactly this.)
    tokio::select! {
        value = fut => Some(value),
        _ = sleep(limit) => None,
    }
}

#[tokio::main]
async fn main() {
    let pong = tokio::time::timeout(Duration::from_secs(1), ping_pong()).await;
    println!("{:?}", pong.expect("ping_pong deadlocked"));
    println!(
        "{:?}",
        with_timeout(async { 5 }, Duration::from_millis(10)).await
    );
    let never = std::future::pending::<()>();
    println!("{:?}", with_timeout(never, Duration::from_millis(10)).await);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Plain #[test]s that build their runtime: this is what `#[tokio::test]` expands to.
    fn current_thread() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    }

    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn concurrent_halves() {
        current_thread().block_on(async {
            // The outer timeout turns a deadlock into a test failure instead of a hang.
            let result = tokio::time::timeout(Duration::from_secs(1), ping_pong()).await;
            assert_eq!(result, Ok((12, 100)));
        });
    }

    #[test]
    fn timeouts() {
        current_thread().block_on(async {
            assert_eq!(
                with_timeout(async { 5 }, Duration::from_secs(1)).await,
                Some(5)
            );
            let never = std::future::pending::<u8>();
            assert_eq!(with_timeout(never, Duration::from_millis(10)).await, None);
        });
    }

    struct SetOnDrop(Arc<AtomicBool>);

    impl Drop for SetOnDrop {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    #[test]
    fn the_loser_is_dropped() {
        current_thread().block_on(async {
            let dropped = Arc::new(AtomicBool::new(false));
            let guard = SetOnDrop(Arc::clone(&dropped));
            let slow = async move {
                let _guard = guard;
                std::future::pending::<()>().await;
            };
            assert_eq!(with_timeout(slow, Duration::from_millis(10)).await, None);
            assert!(dropped.load(Ordering::SeqCst));
        });
    }
}
