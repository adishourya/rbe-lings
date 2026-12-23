# Taking out, sorting, finding

```rust
fn main() {
    let mut list = vec![30, 10, 20, 10];

    println!("{:?}", list.pop()); // Some(10): takes the last one
    list.insert(0, 5); // at position 0; the rest moves up
    let gone = list.remove(1); // takes out position 1 and gives it to you
    println!("{gone} {list:?}"); // 30 [5, 10, 20]

    list.sort();
    list.reverse();
    println!("{list:?} {}", list.contains(&10)); // [20, 10, 5] true
}
```

`pop` gives an `Option`, since the list may be empty. That goes well with `while let`, "as long as
it fits this pattern":

```rust
fn main() {
    let mut stack = vec!["first", "second", "third"];
    while let Some(plate) = stack.pop() {
        println!("{plate}"); // third, second, first
    }
}
```

`insert` and `remove` near the front move everything behind them. For a few hundred items nobody
will notice. If you always take from the front, use a `VecDeque`, a list that's quick at both ends.

> **Footgun** In Python, removing items from a list while a `for` goes through it skips some of
> them, with no message:
>
> `for x in xs: if x == 0: xs.remove(x)` leaves zeros behind if two stand side by side.
>
> In Rust the loop has borrowed the list, so `remove` inside doesn't compile. Build a new list, or
> use `retain` (chapter 13).
