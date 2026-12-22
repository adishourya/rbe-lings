A thread is a second line of work, at the same time as the first. `spawn` starts one, and `join`
waits for it.

<!-- page -->

### When to use it

- **Much to calculate**: split it over the cores. Chapter 28 is entirely about this and works on
  every computer.
- **Something slow in the background**, while the rest goes on.
- For *thousands* of things that mostly wait, such as network connections, there's `async` (chapter
  24).

### In C and Python

```c
#include <pthread.h>
long total = 0;
void *work(void *arg) {
    for (int i = 0; i < 100000; i++) total++;    // two threads: wrong result
    return NULL;
}
```

`total++` is read, add, write. If two threads do this at the same time, additions get lost. C
doesn't say a word about it. In standard Python only one thread runs Python code at a time, so
threads there don't speed up calculations.

### Why Rust does it this way

The same rule as always: many readers or one writer. For threads it means exactly "no data races".
So this comes for free with the borrow checker. It was one of the reasons to make Rust: Mozilla
wanted a browser that used all the cores, without the crashes.

`move` is there because the thread may go on longer than your function, and so mustn't borrow
anything from it. In C you pass a pointer and hope.

Early Rust had lightweight threads of its own. They needed a runtime that was in the way on small
devices, so they were removed before 1.0. Now a Rust thread is an ordinary one from the operating
system.
