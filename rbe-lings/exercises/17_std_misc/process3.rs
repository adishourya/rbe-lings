// Practises: `spawn` starts a child and returns at once; `Child::wait` blocks until it ends and
// returns its `ExitStatus` (`success()`, `code()`).
// RBE: Std misc → Child processes → Wait
//
// Fill in the `todo!()`s.

use std::process::Command;
use std::time::Instant;

// TODO: spawn `sh -c <script>`, wait for it, and return its exit code.
fn exit_code(script: &str) -> Option<i32> {
    todo!()
}

// TODO: spawn ALL the scripts first (keep the `Child`s in a Vec), then wait for each one.
// Return how many exited successfully. Because they run at the same time, three
// `sleep 0.3` children take about 0.3 s in total, not 0.9 s.
fn run_all(scripts: &[&str]) -> usize {
    todo!()
}

fn main() {
    let start = Instant::now();
    let ok = run_all(&["sleep 0.2", "sleep 0.2", "false"]);
    println!("{ok} succeeded; took {:?}", start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn codes() {
        assert_eq!(exit_code("true"), Some(0));
        assert_eq!(exit_code("false"), Some(1));
        assert_eq!(exit_code("exit 42"), Some(42));
    }

    #[test]
    fn parallel() {
        let start = Instant::now();
        assert_eq!(run_all(&["sleep 0.3", "sleep 0.3", "sleep 0.3 && false"]), 2);
        assert!(start.elapsed() < Duration::from_millis(850), "the children ran one by one");
    }
}
