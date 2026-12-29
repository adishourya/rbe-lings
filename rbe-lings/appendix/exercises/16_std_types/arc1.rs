// Practises: `Arc` is the thread-safe `Rc`: its count is updated atomically, so clones can be
// moved into other threads. `Rc` can't cross threads, and the compiler enforces that.
// RBE: Std library types → Arc
//
// TODO: this doesn't compile: "`Rc<Vec<String>>` cannot be sent between threads safely".
// Switch to `Arc`. Nothing else needs to change.

use std::rc::Rc;
use std::thread;

// Thread `i` adds up the lengths of words i, i + workers, i + 2 * workers, ...
// Returns the per-thread totals and the reference count once every thread has finished.
fn lengths_per_thread(words: Vec<String>, workers: usize) -> (Vec<usize>, usize) {
    let shared = Rc::new(words);
    let mut handles = Vec::new();
    for i in 0..workers {
        let shared = Rc::clone(&shared);
        handles.push(thread::spawn(move || {
            shared.iter().skip(i).step_by(workers).map(|w| w.len()).sum::<usize>()
        }));
    }
    let totals = handles.into_iter().map(|h| h.join().unwrap()).collect();
    (totals, Rc::strong_count(&shared))
}

fn main() {
    let words = ["the", "same", "apple"].map(String::from).to_vec();
    println!("{:?}", lengths_per_thread(words, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_between_threads() {
        let words = ["a", "bb", "ccc", "dddd", "eeeee"].map(String::from).to_vec();
        let (totals, count) = lengths_per_thread(words, 2);
        assert_eq!(totals, [1 + 3 + 5, 2 + 4]);
        // Every thread's clone was dropped when its closure finished.
        assert_eq!(count, 1);
    }
}
