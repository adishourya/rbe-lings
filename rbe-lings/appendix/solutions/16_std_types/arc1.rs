use std::sync::Arc;
use std::thread;

fn lengths_per_thread(words: Vec<String>, workers: usize) -> (Vec<usize>, usize) {
    // `Arc` updates its count with atomic instructions, so two threads dropping their clones
    // at the same time can't corrupt it. That is what makes it `Send`; `Rc` is not.
    let shared = Arc::new(words);
    let mut handles = Vec::new();
    for i in 0..workers {
        let shared = Arc::clone(&shared);
        handles.push(thread::spawn(move || {
            shared
                .iter()
                .skip(i)
                .step_by(workers)
                .map(|w| w.len())
                .sum::<usize>()
        }));
    }
    let totals = handles.into_iter().map(|h| h.join().unwrap()).collect();
    (totals, Arc::strong_count(&shared))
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
        let words = ["a", "bb", "ccc", "dddd", "eeeee"]
            .map(String::from)
            .to_vec();
        let (totals, count) = lengths_per_thread(words, 2);
        assert_eq!(totals, [1 + 3 + 5, 2 + 4]);
        // Every thread's clone was dropped when its closure finished.
        assert_eq!(count, 1);
    }
}
