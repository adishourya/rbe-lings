// GOAL
//   Practise tokio basics: `#[tokio::main]` vs building a `Runtime` yourself, `tokio::spawn`,
//   awaiting `JoinHandle`s, and how a panicking task shows up as a `JoinError`.
//
//   The tests show both ways to get a runtime: a hand-built one with `Builder`, and
//   `#[tokio::test]`. (The `job failed on purpose` panic message in the test output is expected.)
//
// DO
//   1. Write the body of `parallel_sum`: spawn one task per chunk
//      (`tokio::spawn(async move { ... })`), keep the `JoinHandle`s, then await them all and
//      return the sum of their results.
//   2. Write the body of `run_jobs`: spawn each job, then await the handles in order. Return the
//      values of the jobs that finished, and how many panicked (their `JoinError` says so).
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   sum = 15
//   ok = [1, 2], panicked = 0
//
// `rbe` also runs the tests at the bottom of this file.

use tokio::task::JoinHandle;

// Sums every chunk in its own task, then adds up the partial sums.
async fn parallel_sum(chunks: Vec<Vec<u64>>) -> u64 {
    // TODO (1): spawn one task per chunk (`tokio::spawn(async move { ... })`), keep the
    // `JoinHandle`s, then await them all and add up the results.
    todo!()
}

// Runs each job in its own task and reports how many finished and how many panicked. A panic
// inside a spawned task does not take down the runtime or the caller: it comes back as a
// `JoinError` with `is_panic() == true`.
async fn run_jobs(jobs: Vec<fn() -> u32>) -> (Vec<u32>, usize) {
    // TODO (2): spawn each job, then await the handles in order. Collect the values of the jobs
    // that finished; count the ones whose `JoinError` says they panicked.
    todo!()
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
