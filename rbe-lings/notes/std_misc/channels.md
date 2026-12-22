A channel is a pipe between threads: one side puts something in, the other takes it out. The threads
share no memory; they send each other messages.

<!-- page -->

### When to use which

- **Channel**: if work or results pass *from one to the other*. For instance, one thread reads files
  and another processes them.
- **`Mutex`**: if several threads work on *the same thing*, such as a shared table.
- **`join`**: if a thread delivers only one result, at the end.

### In C, and why Rust differs

You build a queue with a lock and a condition variable, and it's hard to get right. There's another
danger: you send a pointer, and then go on using it yourself.

In Rust, `send` *moves* the value. Afterwards you no longer have it, so you can't touch it by
accident. Go has channels too and advises the same ("don't use it after you've sent it"), but
doesn't check it.

When all the senders are gone, the receiver's loop ends by itself. If your program hangs here,
there's usually still a `tx` around somewhere that should have been dropped.
