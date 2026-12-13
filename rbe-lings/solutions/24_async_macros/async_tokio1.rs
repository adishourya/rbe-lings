use tokio::task::JoinHandle;

// Sums every chunk in its own task, then adds up the partial sums.
async fn parallel_sum(chunks: Vec<Vec<u64>>) -> u64 {
    // Spawn everything first, then await: awaiting each handle right after spawning it would
    // still be correct, but it would wait for one task before starting the next.
    let handles: Vec<JoinHandle<u64>> = chunks
        .into_iter()
        .map(|chunk| tokio::spawn(async move { chunk.iter().sum() }))
        .collect();
    let mut total = 0;
    for handle in handles {
        // A `JoinHandle` resolves to `Result<T, JoinError>`: the task may have panicked or
        // been cancelled. Here a failure is a bug, so we pass the panic on.
        total += handle.await.expect("summing task failed");
    }
    total
}

// Runs each job in its own task and reports how many finished and how many panicked. A panic
// inside a spawned task does not take down the runtime or the caller: it comes back as a
// `JoinError` with `is_panic() == true`.
async fn run_jobs(jobs: Vec<fn() -> u32>) -> (Vec<u32>, usize) {
    let handles: Vec<_> = jobs
        .into_iter()
        .map(|job| tokio::spawn(async move { job() }))
        .collect();
    let mut ok = Vec::new();
    let mut panicked = 0;
    for handle in handles {
        match handle.await {
            Ok(value) => ok.push(value),
            Err(e) if e.is_panic() => panicked += 1,
            Err(e) => panic!("unexpected join error: {e}"),
        }
    }
    (ok, panicked)
}

// `#[tokio::main]` turns `async fn main` into a plain `main` that builds a multi-threaded
// runtime and calls `block_on` on the body.
#[tokio::main]
async fn main() {
    let total = parallel_sum(vec![vec![1, 2, 3], vec![4, 5], vec![]]).await;
    println!("sum = {total}");
    let (ok, panicked) = run_jobs(vec![|| 1, || 2]).await;
    println!("ok = {ok:?}, panicked = {panicked}");
}

#[cfg(test)]
mod tests {
    use super::*;

    // Building the runtime yourself: what `#[tokio::main]` and `#[tokio::test]` expand to.
    #[test]
    fn sum_on_a_handmade_runtime() {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .build()
            .unwrap();
        let chunks = (0..10)
            .map(|i| (i * 100..(i + 1) * 100).collect())
            .collect();
        assert_eq!(rt.block_on(parallel_sum(chunks)), (0..1000).sum::<u64>());
        assert_eq!(rt.block_on(parallel_sum(vec![])), 0);
    }

    #[tokio::test]
    async fn panics_become_join_errors() {
        let jobs: Vec<fn() -> u32> = vec![|| 7, || panic!("job failed on purpose"), || 9];
        assert_eq!(run_jobs(jobs).await, (vec![7, 9], 1));
    }
}
