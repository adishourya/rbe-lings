# Parallel programming on the computer you have

One processor core stopped getting much faster around 2005. Since then, computers have got faster
mostly by getting *more* cores: a cheap laptop has 4 to 8, a phone about the same. A program that
uses one thread leaves most of that idle. This chapter puts it to work with nothing but the standard
library, so it runs on any computer. No graphics card needed.

## Three kinds of parallel hardware

| Hardware | How much at once | Good at |
| --- | --- | --- |
| CPU cores (threads) | about 4 to 64 | any work, even different work per thread |
| SIMD, inside each core | 4 to 16 numbers | the same arithmetic on neighbouring numbers |
| GPU | thousands | the same small function on a huge amount of data |

This chapter is about the first row. The compiler often gives you the second for free, by turning a
simple loop over a slice into SIMD instructions in a `--release` build. The third is the next
chapter, which works with any brand of GPU.

## Is it worth it?

Suppose you're adjusting 200 holiday photos, and each takes 1 second. Reading the list of files
takes 2 seconds and can't be split. One thread: 202 seconds. Eight threads: 2 + 200 / 8 = 27
seconds. A thousand threads would still need more than 2. The part you can't split sets the limit;
this is *Amdahl's law*.

Threads also cost something: starting one takes tens of microseconds. That's nothing next to a
second of photo work, and far too much for adding two numbers. So: few threads, big pieces of work.

## Coming from Python

In standard Python, the global interpreter lock (GIL) lets only one thread run Python code at a
time. Threads help while waiting (downloads, disks) but not with computing; for that you start whole
processes with `multiprocessing` and copy data between them. (There is a newer build of Python
without the GIL, but it isn't the default.) Rust threads are ordinary operating-system threads. They
run at the same time, in one process, and share memory without copying.

## Coming from C

In C you'd use `pthread_create`, or OpenMP:

```c
long total = 0;
#pragma omp parallel for        // forgot reduction(+:total)
for (int i = 0; i < n; i++)
    total += x[i];              // data race: compiles, runs, wrong answer
```

The compiler accepts this. `total += x[i]` is really three steps (read, add, write), and when two
threads interleave them, one of the adds is lost. The result is usually wrong, sometimes right, and
different on each run.

The same mistake in Rust doesn't compile:

```rust,compile_fail
use std::thread;

fn main() {
    let x = [1, 2, 3, 4];
    let mut total = 0;
    thread::scope(|s| {
        for chunk in x.chunks(2) {
            s.spawn(|| total += chunk.iter().sum::<i32>()); // error[E0499]
        }
    });
}
```

`cannot borrow total as mutable more than once at a time`. Two threads that both want to change
`total` need two `&mut` borrows of it, and there can only be one.

## Why Rust does it this way

The rule "many `&` or one `&mut`" exists for single-threaded reasons too, but it is also exactly the
definition of *no data races*: a data race needs two threads on the same memory, at least one of
them writing. Mozilla backed Rust early on because it wanted a web browser that used every core, and
earlier attempts in C++ had been defeated by this kind of bug. The Rust team calls the result
*fearless concurrency*.

Two traits complete the picture: `Send` (may move to another thread) and `Sync` (may be shared
between threads). The compiler works them out for your types, and `spawn` requires them. That's why
`F: Fn(&T) -> U + Sync` appears in this chapter's signatures.

What Rust does *not* prevent: deadlocks, a result that depends on which thread finishes first, and
code that is correct but slower than one thread. You'll meet that last one in milestone 2.

## See also

- The Book: [Fearless concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html)
- [Fearless Concurrency with Rust](https://blog.rust-lang.org/2015/04/10/Fearless-Concurrency/), the
  2015 post by Aaron Turon
- Chapter 17 of this course: `Send`, `Sync`, atomics and scoped threads
