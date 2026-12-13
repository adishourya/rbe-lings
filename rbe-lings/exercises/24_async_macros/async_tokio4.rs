// Practises: `tokio::sync::mpsc` (bounded channels, async `send` and `recv`, closing when every
// sender is dropped) and `oneshot` replies, in the "actor" pattern.
// Lesson: 24 · Async & Procedural Macros → Tokio: join!, select!, channels and blocking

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
