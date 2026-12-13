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
        // `wait_while` re-checks the condition after every wake-up, so spurious wake-ups and
        // other senders that got there first are handled. We also stop waiting on `closed`,
        // or `close` could leave us asleep forever.
        let mut state = self
            .not_full
            .wait_while(self.state.lock().unwrap(), |s| {
                s.items.len() >= self.capacity && !s.closed
            })
            .unwrap();
        if state.closed {
            return Err(value);
        }
        state.items.push_back(value);
        // One item in, so exactly one receiver can make progress.
        self.not_empty.notify_one();
        Ok(())
    }

    // Blocks while empty and open. `None` once closed and drained.
    fn recv(&self) -> Option<T> {
        let mut state = self
            .not_empty
            .wait_while(self.state.lock().unwrap(), |s| {
                s.items.is_empty() && !s.closed
            })
            .unwrap();
        // Empty here means closed and drained; otherwise there's an item even if closed, so
        // receivers finish the backlog before seeing `None`.
        let item = state.items.pop_front()?;
        self.not_full.notify_one();
        Some(item)
    }

    // Wakes up everyone who is waiting, so they can see `closed`.
    fn close(&self) {
        self.state.lock().unwrap().closed = true;
        // Every waiter must re-check: blocked senders give up, blocked receivers drain or
        // return `None`. `notify_one` would leave the others asleep forever.
        self.not_empty.notify_all();
        self.not_full.notify_all();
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
