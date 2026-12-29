// GOAL
//   Practise a bounded producer/consumer queue from a `Mutex` and two `Condvar`s: waiting in a
//   loop (or with `wait_while`) for a condition, notifying after a change, and shutting down.
//
//   `Channel<T>` holds at most `capacity` items. `send` blocks while it is full; `recv` blocks
//   while it is empty. After `close`, `send` refuses new items and `recv` drains what's left, then
//   returns `None` instead of blocking forever.
//
// DO
//   1. Fill in `send`, `recv` and `close`. Remember: every change that could let a waiting thread
//      proceed must be followed by a notify on the right `Condvar`.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   [1, 2, 3, 4, 5]
//
// `rbe` also runs the tests at the bottom of this file.

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

struct State<T> {
    items: VecDeque<T>,
    closed: bool,
}

struct Channel<T> {
    state: Mutex<State<T>>,
    capacity: usize,
    not_empty: Condvar, // receivers wait on this
    not_full: Condvar,  // senders wait on this
}

impl<T> Channel<T> {
    fn new(capacity: usize) -> Self {
        assert!(capacity > 0);
        Channel {
            state: Mutex::new(State {
                items: VecDeque::new(),
                closed: false,
            }),
            capacity,
            not_empty: Condvar::new(),
            not_full: Condvar::new(),
        }
    }

    // Blocks while full. Returns `Err(value)` if the channel is (or becomes) closed.
    fn send(&self, value: T) -> Result<(), T> {
        todo!()
    }

    // Blocks while empty and open. `None` once closed and drained.
    fn recv(&self) -> Option<T> {
        todo!()
    }

    // Wakes up everyone who is waiting, so they can see `closed`.
    fn close(&self) {
        todo!()
    }

    fn len(&self) -> usize {
        self.state.lock().unwrap().items.len()
    }
}

fn main() {
    let ch = Arc::new(Channel::new(2));
    let producer = {
        let ch = Arc::clone(&ch);
        thread::spawn(move || {
            for i in 1..=5 {
                ch.send(i).unwrap();
            }
            ch.close();
        })
    };
    let mut got = vec![];
    while let Some(x) = ch.recv() {
        got.push(x);
    }
    producer.join().unwrap();
    println!("{got:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_thread() {
        let ch = Channel::new(3);
        ch.send('a').unwrap();
        ch.send('b').unwrap();
        assert_eq!(ch.len(), 2);
        assert_eq!(ch.recv(), Some('a'));
        ch.close();
        assert_eq!(ch.send('c'), Err('c'));
        assert_eq!(ch.recv(), Some('b'));
        assert_eq!(ch.recv(), None);
        assert_eq!(ch.recv(), None);
    }

    #[test]
    fn never_over_capacity() {
        let ch = Arc::new(Channel::new(2));
        let producer = {
            let ch = Arc::clone(&ch);
            thread::spawn(move || {
                for i in 0..200 {
                    ch.send(i).unwrap();
                    assert!(ch.len() <= 2);
                }
                ch.close();
            })
        };
        let mut got = vec![];
        while let Some(x) = ch.recv() {
            got.push(x);
        }
        producer.join().unwrap();
        assert_eq!(got, (0..200).collect::<Vec<_>>());
    }

    #[test]
    fn many_producers_many_consumers() {
        let ch = Arc::new(Channel::new(4));
        let producers: Vec<_> = (0..4u64)
            .map(|p| {
                let ch = Arc::clone(&ch);
                thread::spawn(move || {
                    for i in 0..250 {
                        ch.send(p * 1000 + i).unwrap();
                    }
                })
            })
            .collect();
        let consumers: Vec<_> = (0..3)
            .map(|_| {
                let ch = Arc::clone(&ch);
                thread::spawn(move || {
                    let mut sum = 0u64;
                    let mut n = 0;
                    while let Some(x) = ch.recv() {
                        sum += x;
                        n += 1;
                    }
                    (sum, n)
                })
            })
            .collect();
        for p in producers {
            p.join().unwrap();
        }
        ch.close();
        let (sum, n) = consumers
            .into_iter()
            .map(|c| c.join().unwrap())
            .fold((0, 0), |(s, n), (s2, n2)| (s + s2, n + n2));
        assert_eq!(n, 1000);
        let expected: u64 = (0..4u64)
            .flat_map(|p| (0..250).map(move |i| p * 1000 + i))
            .sum();
        assert_eq!(sum, expected);
    }

    #[test]
    fn close_wakes_a_blocked_sender() {
        let ch = Arc::new(Channel::new(1));
        ch.send(1).unwrap();
        let sender = {
            let ch = Arc::clone(&ch);
            thread::spawn(move || ch.send(2)) // blocks: the channel is full
        };
        thread::sleep(std::time::Duration::from_millis(20));
        ch.close();
        assert_eq!(sender.join().unwrap(), Err(2));
        assert_eq!(ch.recv(), Some(1));
        assert_eq!(ch.recv(), None);
    }
}
