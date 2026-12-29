// Practises: `mpsc` channels: many producer threads, one receiver. Each thread needs its own
// `Sender` (clone it); the receiver's iterator ends once every `Sender` is dropped.
// RBE: Std misc → Channels
//
// TODO (1): `collect_ids` doesn't compile: the first thread's `move` closure takes `tx`, so the
// next iteration has none left. Give each thread its own clone.
// TODO (2): fill in `sum_of_squares`.

use std::sync::mpsc;
use std::thread;

// Thread `id` sends its id. Returns every id received, sorted.
fn collect_ids(n: i32) -> Vec<i32> {
    let (tx, rx) = mpsc::channel();
    let mut children = Vec::new();
    for id in 0..n {
        let child = thread::spawn(move || {
            tx.send(id).unwrap();
        });
        children.push(child);
    }
    // We know exactly how many messages are coming, so receive that many.
    let mut ids: Vec<i32> = (0..n).map(|_| rx.recv().unwrap()).collect();
    for child in children {
        child.join().unwrap();
    }
    ids.sort();
    ids
}

// Spawn a thread for each i in 1..=n that sends i * i. Then add up everything received using
// `for x in rx` (or `rx.iter().sum()`), which only stops when *all* senders are gone: so drop
// your own `tx` first, or it waits forever.
fn sum_of_squares(n: u64) -> u64 {
    todo!()
}

fn main() {
    println!("{:?}", collect_ids(3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids() {
        assert_eq!(collect_ids(5), [0, 1, 2, 3, 4]);
    }

    #[test]
    fn squares() {
        assert_eq!(sum_of_squares(10), 385);
        assert_eq!(sum_of_squares(0), 0);
    }
}
