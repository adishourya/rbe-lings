use std::sync::mpsc;
use std::thread;

fn collect_ids(n: i32) -> Vec<i32> {
    let (tx, rx) = mpsc::channel();
    let mut children = Vec::new();
    for id in 0..n {
        // Each clone is another handle on the same channel; the closure moves only its own.
        let thread_tx = tx.clone();
        let child = thread::spawn(move || {
            thread_tx.send(id).unwrap();
        });
        children.push(child);
    }
    let mut ids: Vec<i32> = (0..n).map(|_| rx.recv().unwrap()).collect();
    for child in children {
        child.join().unwrap();
    }
    ids.sort();
    ids
}

fn sum_of_squares(n: u64) -> u64 {
    let (tx, rx) = mpsc::channel();
    for i in 1..=n {
        let tx = tx.clone();
        thread::spawn(move || tx.send(i * i).unwrap());
    }
    // Our own sender would keep the channel open forever; once it is gone, the iterator ends
    // as soon as the last thread drops its clone.
    drop(tx);
    rx.iter().sum()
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
