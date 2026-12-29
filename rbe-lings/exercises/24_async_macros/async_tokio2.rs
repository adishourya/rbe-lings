// GOAL
//   Practise what `tokio::spawn` demands of a future: `'static` (it owns everything it uses) and
//   `Send` (no `std::sync::MutexGuard`, `Rc` or other non-`Send` value held across an `.await`).
//
// DO
//   1. Neither function compiles. Read the errors ("async block may outlive the current function",
//      "borrowed data escapes", "future cannot be sent between threads safely") and fix them:
//      - In `count_words`, give each task its own `Arc` and move it in. Make sure the mutex guard
//        is dropped before the `.await` (keep the `yield_now().await`).
//      - In `longest_line`, give each task an owned copy of its line.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   6 words
//   longest line: 4
//
// `rbe` also runs the tests at the bottom of this file.

use std::sync::{Arc, Mutex};
use tokio::task::yield_now;

// Counts words across documents, one task per document, into a shared tally.
async fn count_words(docs: Vec<String>) -> usize {
    let total = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for doc in docs {
        handles.push(tokio::spawn(async {
            let n = doc.split_whitespace().count();
            let mut t = total.lock().unwrap();
            *t += n;
            yield_now().await;
        }));
    }
    for h in handles {
        h.await.unwrap();
    }
    *total.lock().unwrap()
}

// Finds the longest line, with each line checked in its own task.
async fn longest_line(text: &str) -> usize {
    let mut handles = Vec::new();
    for line in text.lines() {
        handles.push(tokio::spawn(async move { line.chars().count() }));
    }
    let mut best = 0;
    for h in handles {
        best = best.max(h.await.unwrap());
    }
    best
}

#[tokio::main]
async fn main() {
    let docs = vec!["the quick brown fox".to_string(), "jumps over".to_string()];
    println!("{} words", count_words(docs).await);
    println!("longest line: {}", longest_line("ab\nabcd\nabc").await);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Plain #[test]s that build their runtime, i.e. what `#[tokio::test]` expands to.
    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap()
    }

    #[test]
    fn words() {
        let docs = (0..20).map(|i| "w ".repeat(i)).collect();
        assert_eq!(
            runtime().block_on(count_words(docs)),
            (0..20).sum::<usize>()
        );
    }

    #[test]
    fn lines() {
        let rt = runtime();
        assert_eq!(rt.block_on(longest_line("a\nhello there\nxyz")), 11);
        assert_eq!(rt.block_on(longest_line("")), 0);
    }
}
