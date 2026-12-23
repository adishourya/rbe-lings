use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

fn count_words(texts: Vec<String>) -> HashMap<String, i32> {
    let counts = Mutex::new(HashMap::new());
    thread::scope(|s| {
        for text in &texts {
            s.spawn(|| {
                for word in text.split_whitespace() {
                    *counts.lock().unwrap().entry(word.to_string()).or_insert(0) += 1;
                }
            });
        }
    });
    counts.into_inner().unwrap()
}

fn sell(stock: i32, buyers: i32) -> i32 {
    let stock = Arc::new(Mutex::new(stock));
    let mut workers = Vec::new();
    for _ in 0..buyers {
        let stock = Arc::clone(&stock);
        workers.push(thread::spawn(move || {
            let mut left = stock.lock().unwrap(); // look and take under the same lock
            if *left > 0 {
                *left -= 1;
                return true;
            }
            false
        }));
    }
    workers
        .into_iter()
        .filter_map(|w| w.join().ok())
        .filter(|got| *got)
        .count() as i32
}

fn main() {
    let counts = count_words(vec![String::from("tea cake"), String::from("tea tea")]);
    println!("{:?} {}", counts.get("tea"), sell(3, 10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let counts = count_words(vec![
            String::from("tea cake"),
            String::from("tea tea"),
            String::new(),
        ]);
        assert_eq!(
            (counts.get("tea"), counts.get("cake"), counts.len()),
            (Some(&3), Some(&1), 2)
        );
        for _ in 0..50 {
            assert_eq!(sell(3, 10), 3);
        }
        assert_eq!(sell(10, 4), 4);
    }
}
