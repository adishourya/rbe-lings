# A tiny task executor

`block_on` runs one future. A real program wants many independent futures running at once:
one per connection, per timer, per background job. Each such top-level future is a *task*,
and an *executor* decides which task to poll next. With what you have seen so far you can
build one in about 50 lines.

## Tasks and the run queue

The design (it is the one from the Async Book, and the core of every real runtime):

- A **run queue** holds tasks that are ready to make progress. Here it is a
  `std::sync::mpsc` channel: the executor owns the `Receiver`, everyone else holds `Sender`s.
- A **task** is an `Arc` holding the future and a `Sender` for the run queue.
- The task **is its own waker**: `impl Wake for Task`, and waking simply sends the task back
  onto the queue.
- The executor loop: receive a task, poll its future once with a waker made from that task,
  and if it is still pending, keep it (inside the task) until somebody wakes it.

```rust,ignore
type BoxFuture = Pin<Box<dyn Future<Output = ()> + Send>>;

struct Task {
    future: Mutex<Option<BoxFuture>>,
    queue: Sender<Arc<Task>>,
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        let queue = self.queue.clone();
        let _ = queue.send(self); // the executor may be gone: ignore
    }
}

fn run(ready: Receiver<Arc<Task>>) {
    while let Ok(task) = ready.recv() {
        let mut slot = task.future.lock().unwrap();
        if let Some(mut fut) = slot.take() {
            let waker = Waker::from(Arc::clone(&task));
            if fut.as_mut().poll(&mut Context::from_waker(&waker)).is_pending() {
                *slot = Some(fut); // not done: put it back for the next wake-up
            }
        }
    }
}
```

Some choices are forced by the types:

- Tasks hold different future types, so they are boxed as `dyn Future`. `poll` needs
  `Pin<&mut ...>`, and `Pin<Box<dyn Future>>` provides that: a boxed future never moves even
  when the box does.
- `Wake` requires `Send + Sync`, so the future sits behind a `Mutex`, and the future itself
  must be `Send`.
- The future is an `Option` so a finished task can drop its future early, and so a task woken
  twice before it runs (it is then queued twice) finds `None` the second time and is skipped.

## When does it stop?

`recv` returns `Err` once every `Sender` is gone. Senders live in the spawner and in each task.
So the loop ends when the spawner has been dropped and no task is alive anywhere, that is when
every task has either finished or is stuck in `Pending` with nobody holding its waker. A task
in that last state is simply dropped: it will never run again, and no error is reported.

## Cooperative scheduling

Nothing in this executor can interrupt a task. A task runs until its `poll` returns, which
happens only at an `.await` on a pending future (or at the end). This is *cooperative*
multitasking, and it has two consequences:

1. Code between two `.await`s runs without interruption on this thread. With one thread, you
   need no locks for state that is never held across an `.await`.
2. A task that computes for a long time without awaiting holds up every other task. Long loops
   should occasionally `yield_now().await`: a future that wakes itself and returns `Pending`
   once, which puts the task at the back of the queue and lets the others run.

With a FIFO run queue, tasks interleave in a predictable order, which the second exercise has
you trace by hand:

```rust,ignore
spawn(async { log("a1"); yield_now().await; log("a2"); });
spawn(async { log("b1"); });
// queue: a, b       -> poll a: "a1", a re-queues itself -> queue: b, a
// poll b: "b1" done -> queue: a
// poll a: "a2" done
```

## What real executors add

Tokio's scheduler is this design plus: one run queue per worker thread with work stealing
between them, an I/O driver (epoll/kqueue/IOCP) and a timer wheel that call wakers, a
"budget" that forces tasks to yield after a while, and a `JoinHandle` per task carrying its
output back to whoever spawned it. The skeleton is the same.

## See also

- [The Async Book](https://rust-lang.github.io/async-book/), which builds this executor step
  by step
- [`std::task::Wake`](https://doc.rust-lang.org/std/task/trait.Wake.html)
- [`std::sync::mpsc`](https://doc.rust-lang.org/std/sync/mpsc/index.html)
- [Making the tokio scheduler 10x faster](https://tokio.rs/blog/2019-10-scheduler), a tour of
  a production scheduler
