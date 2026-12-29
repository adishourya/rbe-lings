// GOAL
//   Practise a small single-threaded task executor: tasks are `Arc`s that implement `Wake` by
//   sending themselves back onto a channel, the run queue.
//
//   Fill in the three TODOs below; the structs and `new_executor` are done.
//
// DO
//   1. In `wake`, put this task back on the run queue.
//   2. In `spawn`, wrap the future in a new `Task` and queue it.
//   3. In `run`, receive tasks until `recv` fails. For each, take its future out of the slot (skip
//      it if it is `None`), poll it once with a waker made from the task, and put it back if it is
//      still pending. Return how many polls there were.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   task 0 done
//   task 1 done
//   task 2 done
//   6 polls
//
// `rbe` also runs the tests at the bottom of this file.

use std::future::Future;
use std::pin::Pin;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

type BoxFuture = Pin<Box<dyn Future<Output = ()> + Send>>;

// A task is a future plus a way to put itself back on the run queue. The future sits behind a
// `Mutex<Option<..>>`: `Wake` needs `Send + Sync`, and `None` marks a finished task.
struct Task {
    future: Mutex<Option<BoxFuture>>,
    queue: Sender<Arc<Task>>,
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        // TODO (1): put this task back on the run queue.
        todo!()
    }
}

#[derive(Clone)]
struct Spawner {
    queue: Sender<Arc<Task>>,
}

impl Spawner {
    fn spawn(&self, fut: impl Future<Output = ()> + Send + 'static) {
        // TODO (2): wrap the future in a new `Task` and queue it.
        todo!()
    }
}

struct Executor {
    ready: Receiver<Arc<Task>>,
}

fn new_executor() -> (Executor, Spawner) {
    let (queue, ready) = channel();
    (Executor { ready }, Spawner { queue })
}

impl Executor {
    // Runs tasks until the queue is empty and can never fill again: `recv` fails once every
    // `Sender` is gone, i.e. the spawners are dropped and every task has finished (or is stuck
    // with nobody holding its waker). Returns the number of polls.
    fn run(self) -> usize {
        // TODO (3): receive tasks until `recv` fails. For each, take its future out of the slot
        // (skip it if it is `None`), poll it once with a waker made from the task, and put it
        // back if it is still pending. Count the polls.
        todo!()
    }
}

// Pending once (after asking to be rescheduled), then ready.
struct YieldNow(bool);

impl Future for YieldNow {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

fn main() {
    let (executor, spawner) = new_executor();
    for id in 0..3 {
        spawner.spawn(async move {
            YieldNow(false).await;
            println!("task {id} done");
        });
    }
    drop(spawner);
    println!("{} polls", executor.run());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_everything() {
        let (executor, spawner) = new_executor();
        let out = Arc::new(Mutex::new(Vec::new()));
        for i in 0..4 {
            let out = Arc::clone(&out);
            spawner.spawn(async move { out.lock().unwrap().push(i) });
        }
        drop(spawner);
        assert_eq!(executor.run(), 4);
        assert_eq!(*out.lock().unwrap(), [0, 1, 2, 3]);
    }

    #[test]
    fn pending_tasks_come_back() {
        let (executor, spawner) = new_executor();
        let out = Arc::new(Mutex::new(Vec::new()));
        let inner = spawner.clone();
        let log = Arc::clone(&out);
        spawner.spawn(async move {
            YieldNow(false).await;
            log.lock().unwrap().push("outer");
            // Tasks can spawn tasks.
            let log2 = Arc::clone(&log);
            inner.spawn(async move { log2.lock().unwrap().push("inner") });
        });
        drop(spawner);
        // outer: 2 polls, inner: 1 poll.
        assert_eq!(executor.run(), 3);
        assert_eq!(*out.lock().unwrap(), ["outer", "inner"]);
    }
}
