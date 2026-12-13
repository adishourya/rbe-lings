use tokio::sync::{mpsc, oneshot};

// `producers` tasks each send `id * 1000 + k` for k in 0..per, into one bounded channel. Returns
// everything received, in arrival order.
async fn gather(producers: u32, per: u32) -> Vec<u32> {
    // Bounded: a producer that gets 4 messages ahead of the consumer waits in `send().await`.
    // That back-pressure is why tokio's `send` is async, unlike `std::sync::mpsc::Sender::send`.
    let (tx, mut rx) = mpsc::channel(4);
    for id in 0..producers {
        let tx = tx.clone();
        tokio::spawn(async move {
            for k in 0..per {
                tx.send(id * 1000 + k).await.expect("receiver dropped");
            }
        });
    }
    // `recv` returns `None` only once every `Sender` is gone. Our own would keep it waiting
    // forever, so drop it now that each producer has a clone.
    drop(tx);
    let mut out = Vec::new();
    while let Some(v) = rx.recv().await {
        out.push(v);
    }
    out
}

// The "actor" pattern: one task owns the state, everyone else talks to it through a channel.
// A request that needs an answer carries a `oneshot::Sender` for the reply.
enum Command {
    Add(u64),
    Get(oneshot::Sender<u64>),
}

fn spawn_counter() -> mpsc::Sender<Command> {
    let (tx, mut rx) = mpsc::channel(16);
    tokio::spawn(async move {
        let mut total = 0;
        // The actor stops by itself once every handle to it has been dropped.
        while let Some(cmd) = rx.recv().await {
            match cmd {
                Command::Add(n) => total += n,
                // The asker may have given up; a failed reply is not our problem.
                Command::Get(reply) => {
                    let _ = reply.send(total);
                }
            }
        }
    });
    tx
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
