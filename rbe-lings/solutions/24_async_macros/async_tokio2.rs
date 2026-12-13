use std::sync::{Arc, Mutex};
use tokio::task::yield_now;

// Counts words across documents, one task per document, into a shared tally.
async fn count_words(docs: Vec<String>) -> usize {
    let total = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for doc in docs {
        // `tokio::spawn` needs a `'static` future: the task may outlive this function's stack
        // frame, so it must own what it uses. `move` gives it `doc` and its own `Arc`.
        let total = Arc::clone(&total);
        handles.push(tokio::spawn(async move {
            let n = doc.split_whitespace().count();
            // The guard lives only inside this block, so it is dropped before the `.await`.
            // A `std::sync::MutexGuard` is not `Send`; holding one across an `.await` makes the
            // whole future non-`Send`, and a multi-threaded runtime can't move it between threads.
            {
                let mut t = total.lock().unwrap();
                *t += n;
            }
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
        // Borrowing `line` from `text` isn't `'static`; an owned copy is.
        let line = line.to_owned();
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
