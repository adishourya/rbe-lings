# Your own iterator

What is an iterator really? A trait with one method you have to write:

```rust,ignore
trait Iterator {
    type Item; // what comes out
    fn next(&mut self) -> Option<Self::Item>; // the next one, or None at the end
}
```

That's all. `map`, `filter`, `sum` and the seventy others are default methods built on `next`. So
if you write one method, you get all of them:

```rust
struct Countdown {
    n: i32,
}

impl Iterator for Countdown {
    type Item = i32;

    fn next(&mut self) -> Option<i32> {
        if self.n == 0 {
            return None;
        }
        self.n -= 1;
        Some(self.n + 1)
    }
}

fn main() {
    for i in (Countdown { n: 3 }) {
        print!("{i} "); // 3 2 1
    }
    let sum: i32 = Countdown { n: 4 }.filter(|n| n % 2 == 0).sum();
    println!("{sum}"); // 6
}
```

Now you can see what `for` does: it calls `next` until `None` comes.

An iterator needn't ever end. `(1..)` counts on for good, and `.take(5)` or `.take_while(...)`
stops it in time. That works because nothing is done before somebody asks.

For small ones you don't need a struct. `successors` says how to get from one to the next:

```rust
fn main() {
    let powers: Vec<i32> = std::iter::successors(Some(1), |n| Some(n * 2)).take(6).collect();
    println!("{powers:?}"); // [1, 2, 4, 8, 16, 32]
}
```

> **In Python** you'd write a generator with `yield`. Its state is hidden. Here it's in the struct,
> and you can see it.
