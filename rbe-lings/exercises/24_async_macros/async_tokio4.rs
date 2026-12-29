// GOAL
//   Practise `tokio::sync::mpsc` (bounded channels, async `send` and `recv`, closing when every
//   sender is dropped) and `oneshot` replies, in the "actor" pattern.
//
// DO
//   1. Write the body of `gather`: make a bounded channel (capacity 4), and spawn one producer
//      task per id (0, 1, ... below `producers`), each with its own `Sender`. Each one sends
//      `id * 1000 + k` for `k` in `0..per`. Then receive until the channel is closed, and return
//      everything in the order it arrived. The loop only ends once every sender is gone.
//   2. Write the body of `spawn_counter`: make a channel, spawn a task that owns a running total
//      and handles each `Command` until the channel closes, and return the sender. `Add` adds to
//      the total, and `Get` is answered through its oneshot.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS
//   First the six numbers 0, 1, 2, 1000, 1001 and 1002, as a list. Their order may change from run
//   to run, but the numbers of one producer stay in order. Then: counter = 42
//
// `rbe` also runs the tests at the bottom of this file.

use tokio::sync::{mpsc, oneshot};

// `producers` tasks each send `id * 1000 + k` for k in 0..per, into one bounded channel. Returns
// everything received, in arrival order.
async fn gather(producers: u32, per: u32) -> Vec<u32> {
    // TODO (1): make a bounded channel (capacity 4), spawn one producer task per id, each with
    // its own `Sender`, then receive until the channel is closed. Careful: the loop only ends
    // once EVERY sender is gone.
    todo!()
}

// The "actor" pattern: one task owns the state, everyone else talks to it through a channel.
// A request that needs an answer carries a `oneshot::Sender` for the reply.
enum Command {
    Add(u64),
    Get(oneshot::Sender<u64>),
}

fn spawn_counter() -> mpsc::Sender<Command> {
    // TODO (2): make a channel, spawn a task that owns a running total and handles each
    // `Command` until the channel closes (reply to `Get` through its oneshot), return the sender.
    todo!()
}

async fn get(counter: &mpsc::Sender<Command>) -> u64 {
    let (reply, answer) = oneshot::channel();
    counter.send(Command::Get(reply)).await.unwrap();
    answer.await.unwrap()
}

#[tokio::main]
async fn main() {
    println!("{:?}", gather(2, 3).await);
    let counter = spawn_counter();
    counter.send(Command::Add(40)).await.unwrap();
    counter.send(Command::Add(2)).await.unwrap();
    println!("counter = {}", get(&counter).await);
}

#[cfg(test)]
mod tests {
    use super::*;

    // Plain #[test]s that build their runtime: this is what `#[tokio::test]` expands to.
    fn current_thread() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    }

    fn multi_thread() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap()
    }

    #[test]
    fn everything_arrives() {
        multi_thread().block_on(async {
            let out = gather(3, 50).await;
            let mut sorted = out.clone();
            sorted.sort();
            let expected: Vec<u32> = (0..3)
                .flat_map(|id| (0..50).map(move |k| id * 1000 + k))
                .collect();
            assert_eq!(sorted, expected);
            // Messages from one producer arrive in the order it sent them.
            for id in 0..3 {
                let mine: Vec<u32> = out.iter().copied().filter(|v| v / 1000 == id).collect();
                assert!(mine.is_sorted());
            }
            assert!(gather(0, 10).await.is_empty());
        });
    }

    #[test]
    fn counter_actor() {
        current_thread().block_on(async {
            let counter = spawn_counter();
            assert_eq!(get(&counter).await, 0);
            let other = counter.clone();
            counter.send(Command::Add(2)).await.unwrap();
            other.send(Command::Add(3)).await.unwrap();
            assert_eq!(get(&other).await, 5);
        });
    }
}
