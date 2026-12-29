// GOAL
//   Practise `Mutex` guards and their scope, recovering from a poisoned mutex with
//   `PoisonError::into_inner`, and `RwLock` for many readers / one writer.
//
// DO
//   1. Fill in `count_words`: several threads each count the words of some texts into ONE shared
//      `HashMap` behind an `Arc<Mutex<..>>`.
//   2. Fill in `push_lossy`: append to the log even if a previous holder of the lock panicked (the
//      log is valid after every push, so poisoning doesn't matter here).
//   3. Fill in `Registry::register` and `Registry::contains` with the `RwLock`.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   [("a", 2), ("b", 2), ("c", 1)]
//   ["started"]
//   true false true
//
// `rbe` also runs the tests at the bottom of this file.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

// Splits `texts` over `workers` threads (thread i takes texts i, i + workers, ...); every thread
// adds its words (split on whitespace) to the shared map.
fn count_words(texts: Vec<String>, workers: usize) -> HashMap<String, usize> {
    let texts = Arc::new(texts);
    let counts = Arc::new(Mutex::new(HashMap::new()));
    let handles: Vec<_> = (0..workers)
        .map(|i| {
            let texts = Arc::clone(&texts);
            let counts = Arc::clone(&counts);
            thread::spawn(move || todo!())
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    // Every thread is done, so this is the last `Arc`: take the map out of it.
    Arc::try_unwrap(counts).unwrap().into_inner().unwrap()
}

fn push_lossy(log: &Mutex<Vec<String>>, line: &str) {
    todo!()
}

// Names, read by many threads and written rarely.
struct Registry {
    names: RwLock<Vec<String>>,
}

impl Registry {
    // Adds `name` unless it's already there; returns whether it was added.
    fn register(&self, name: &str) -> bool {
        todo!()
    }

    fn contains(&self, name: &str) -> bool {
        todo!()
    }
}

fn main() {
    let texts = vec!["a b a".to_string(), "b c".to_string()];
    let mut counts: Vec<_> = count_words(texts, 2).into_iter().collect();
    counts.sort();
    println!("{counts:?}");

    let log = Mutex::new(vec![]);
    push_lossy(&log, "started");
    println!("{:?}", log.lock().unwrap());

    let reg = Registry {
        names: RwLock::new(vec![]),
    };
    println!(
        "{} {} {}",
        reg.register("ann"),
        reg.register("ann"),
        reg.contains("ann")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        let texts: Vec<String> = ["the cat", "the dog", "a cat", "the end"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        for workers in [1, 3, 8] {
            let c = count_words(texts.clone(), workers);
            assert_eq!(c["the"], 3);
            assert_eq!(c["cat"], 2);
            assert_eq!(c["end"], 1);
            assert_eq!(c.len(), 5);
        }
    }

    #[test]
    fn survives_poison() {
        let log = Arc::new(Mutex::new(vec!["one".to_string()]));
        let l2 = Arc::clone(&log);
        // This thread panics while it holds the lock, which poisons the mutex.
        let r = thread::spawn(move || {
            let _guard = l2.lock().unwrap();
            panic!("boom (expected: this test poisons a mutex on purpose)");
        })
        .join();
        assert!(r.is_err());
        assert!(log.is_poisoned());
        push_lossy(&log, "two");
        push_lossy(&log, "three");
        let v = log.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(*v, ["one", "two", "three"]);
    }

    #[test]
    fn registry() {
        let reg = Arc::new(Registry {
            names: RwLock::new(vec![]),
        });
        let handles: Vec<_> = (0..8)
            .map(|i| {
                let reg = Arc::clone(&reg);
                thread::spawn(move || reg.register(&format!("user{}", i % 4)))
            })
            .collect();
        let added = handles.into_iter().map(|h| h.join().unwrap());
        assert_eq!(added.filter(|&a| a).count(), 4);
        assert!(reg.contains("user3"));
        assert!(!reg.contains("user4"));
        assert_eq!(reg.names.read().unwrap().len(), 4);
    }
}
