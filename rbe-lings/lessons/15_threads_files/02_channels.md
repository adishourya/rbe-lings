# Sending results: channels

Threads can pass each other values through a **channel**. It has two ends, one to send and one to
receive:

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (sender, receiver) = mpsc::channel();

    for name in ["Ann", "Ben"] {
        let sender = sender.clone(); // each thread has its own sender
        thread::spawn(move || {
            for i in 1..=2 {
                sender.send(format!("{name}: order {i}")).unwrap();
            }
        }); // and its sender ends here
    }
    drop(sender); // the first one, which nobody uses

    for message in receiver {
        println!("{message}"); // the order can be different each time
    }
}
```

- `mpsc` means "multiple producers, single consumer": many may send, one receives.
- `receiver.recv()` waits for the next message. The `for` does that until all senders are gone.
- **That's why there's `drop(sender)`.** As long as one sender exists, the loop waits for more,
  forever. If your program hangs, look for this first.

What you send is *moved*. After `send(order)`, `order` is no longer yours, so two threads can never
change it at the same time. No lock, no agreement needed.

> **In Python** that's `queue.Queue`. But after `put(x)` you still have `x`, and if you change it,
> the other side sees the change.

> **Curious?** What if one side sends faster than the other receives? Then the messages pile up.
> `mpsc::sync_channel(10)` has room for ten, and makes the sender wait when it's full.
