// GOAL
//   Practise cooperative scheduling: a task only gives up the thread at an `.await` that returns
//   `Pending`, a yield puts it at the back of the run queue, and a task that is pending without a
//   wake-up is silently dropped.
//
//   The executor is the one from the last exercise (finished).
//
// DO
//   1. Fill in `YieldNow::poll`: the first call makes sure that the executor will poll this task
//      again, and returns `Pending`. The second call returns `Ready`.
//   2. In the test `predict_the_interleaving`, predict what `scenario` returns: the log, and the
//      number of polls. Work it out before you run it.
//
// RULES
//   - Leave `main` as it is. In the tests, change only what the steps say.
//
// PRINTS
//   The log and the number of polls. They aren't shown here, because they're the answer to step 2.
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
        // Waking = rescheduling. If the executor is gone, there is nobody to run us: ignore.
        let queue = self.queue.clone();
        let _ = queue.send(self);
    }
}

#[derive(Clone)]
struct Spawner {
    queue: Sender<Arc<Task>>,
}

impl Spawner {
    fn spawn(&self, fut: impl Future<Output = ()> + Send + 'static) {
        let task = Arc::new(Task {
            future: Mutex::new(Some(Box::pin(fut))),
            queue: self.queue.clone(),
        });
        self.queue.send(task).expect("executor dropped");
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
        let mut polls = 0;
        while let Ok(task) = self.ready.recv() {
            let mut slot = task.future.lock().unwrap();
            // A task can be woken twice before it runs; the second run finds `None`.
            if let Some(mut fut) = slot.take() {
                let waker = Waker::from(Arc::clone(&task));
                let mut cx = Context::from_waker(&waker);
                polls += 1;
                if fut.as_mut().poll(&mut cx).is_pending() {
                    *slot = Some(fut);
                }
            }
        }
        polls
    }
}

// Gives other tasks a turn: pending once, after rescheduling itself at the back of the queue.
struct YieldNow(bool);

impl Future for YieldNow {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        // TODO (1): the first poll returns `Pending`, but first make sure the executor will
        // poll this task again. The second poll returns `Ready`.
        todo!()
    }
}

fn yield_now() -> YieldNow {
    YieldNow(false)
}

type Log = Arc<Mutex<Vec<&'static str>>>;

fn scenario() -> (Vec<&'static str>, usize) {
    let (executor, spawner) = new_executor();
    let log: Log = Arc::default();
    let l = Arc::clone(&log);
    spawner.spawn(async move {
        l.lock().unwrap().push("a1");
        yield_now().await;
        l.lock().unwrap().push("a2");
        yield_now().await;
        l.lock().unwrap().push("a3");
    });
    let l = Arc::clone(&log);
    spawner.spawn(async move {
        l.lock().unwrap().push("b1");
        yield_now().await;
        l.lock().unwrap().push("b2");
    });
    let l = Arc::clone(&log);
    spawner.spawn(async move {
        l.lock().unwrap().push("c1");
    });
    let l = Arc::clone(&log);
    spawner.spawn(async move {
        l.lock().unwrap().push("d1");
        // Pending forever, and nobody keeps its waker: the task is dropped, not run again.
        std::future::pending::<()>().await;
        l.lock().unwrap().push("d2");
    });
    drop(spawner);
    let polls = executor.run();
    let log = log.lock().unwrap().clone();
    (log, polls)
}

fn main() {
    let (log, polls) = scenario();
    println!("{log:?} in {polls} polls");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yield_now_yields_once() {
        let mut fut = yield_now();
        let mut cx = Context::from_waker(Waker::noop());
        assert!(Pin::new(&mut fut).poll(&mut cx).is_pending());
        assert!(Pin::new(&mut fut).poll(&mut cx).is_ready());
    }

    #[test]
    fn predict_the_interleaving() {
        // TODO (2): predict the log and the number of polls.
        let expected = ["a1", "a2", "a3", "b1", "b2", "c1", "d1", "d2"];
        let polls = 0;
        assert_eq!(scenario(), (expected.to_vec(), polls));
    }
}
