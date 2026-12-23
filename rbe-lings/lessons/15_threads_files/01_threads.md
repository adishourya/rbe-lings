# Two things at once: threads

Your computer has several cores, and so far you've used one. A **thread** is a second line of work
inside your program:

```rust
use std::thread;

fn main() {
    let numbers: Vec<u64> = (1..=1000).collect();

    let worker = thread::spawn(move || {
        let sum: u64 = numbers.iter().sum();
        sum
    });

    println!("meanwhile, in main");
    let sum = worker.join().unwrap(); // wait for it, and get its result
    println!("{sum}"); // 500500
}
```

- `spawn` starts the closure on a new thread and goes on at once.
- `join` waits until it's finished. It gives a `Result`: an `Err` if the thread panicked.
- `move`: the thread may outlive the function that started it, so it can't just borrow `numbers`.
  Without `move` the compiler says so.

If `main` ends, the program ends, no matter what the others are doing. So keep what `spawn` gives
you, and `join` it.

If you know that the threads end before the block does, use a **scope**. Then they may borrow:

```rust
use std::thread;

fn main() {
    let numbers: Vec<u64> = (1..=1000).collect();
    let (left, right) = numbers.split_at(500);

    let total = thread::scope(|s| {
        let a = s.spawn(|| left.iter().sum::<u64>());
        let b = s.spawn(|| right.iter().sum::<u64>());
        a.join().unwrap() + b.join().unwrap()
    }); // all threads have ended here
    println!("{total}");
}
```

Starting a thread costs some hundredths of a millisecond. For a thousand numbers that's not worth
it. For a hundred million it is.

## The usual mistake in C

```c,wrong
void *greet(void *data) {
    printf("order %d\n", *(int *)data); // reads i of main, whatever it is by now
    return NULL;
}

int main(void) {
    pthread_t t[3];
    for (int i = 0; i < 3; i++)
        pthread_create(&t[i], NULL, greet, &i); // all three get the same address
    for (int i = 0; i < 3; i++)
        pthread_join(t[i], NULL);
}
# #include <pthread.h>
# #include <stdio.h>
```

You'd expect the orders 0, 1 and 2. You may get 1, 2, 3, or 2 twice, or something else on every
run: the threads look at `i` while `main` goes on changing it, and after the first loop `i` is gone
altogether. In Rust, `spawn` with a borrowed `i` doesn't compile.
