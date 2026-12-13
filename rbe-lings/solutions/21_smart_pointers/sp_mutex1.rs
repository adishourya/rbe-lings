use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

fn count_words(texts: Vec<String>, workers: usize) -> HashMap<String, usize> {
    let texts = Arc::new(texts);
    let counts = Arc::new(Mutex::new(HashMap::new()));
    let handles: Vec<_> = (0..workers)
        .map(|i| {
            let texts = Arc::clone(&texts);
            let counts = Arc::clone(&counts);
            thread::spawn(move || {
                for text in texts.iter().skip(i).step_by(workers) {
                    // Count locally first, then lock once per text: holding the lock only for
                    // the merge keeps the threads from queueing up behind each other.
                    let mut local: HashMap<&str, usize> = HashMap::new();
                    for w in text.split_whitespace() {
                        *local.entry(w).or_default() += 1;
                    }
                    let mut shared = counts.lock().unwrap();
                    for (w, n) in local {
                        *shared.entry(w.to_string()).or_default() += n;
                    }
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    Arc::try_unwrap(counts).unwrap().into_inner().unwrap()
}

fn push_lossy(log: &Mutex<Vec<String>>, line: &str) {
    // Poisoning means "a thread panicked while holding this". A `Vec` that only ever gets
    // whole pushes is consistent at every point, so it's safe to keep using it.
    let mut guard = log.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.push(line.to_string());
}

struct Registry {
    names: RwLock<Vec<String>>,
}

impl Registry {
    fn register(&self, name: &str) -> bool {
        // Check and insert under ONE write guard. Checking under a read guard, dropping it and
        // then taking the write guard would let two threads both see "absent" and both insert.
        let mut names = self.names.write().unwrap();
        if names.iter().any(|n| n == name) {
            return false;
        }
        names.push(name.to_string());
        true
    }

    fn contains(&self, name: &str) -> bool {
        // Readers don't block each other.
        self.names.read().unwrap().iter().any(|n| n == name)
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
