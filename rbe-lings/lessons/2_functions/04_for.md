# Counting with `for`

`for` goes through a series of values, one by one. `1..5` is a *range*. It starts at 1 and stops
**before** 5, like Python's `range(1, 5)`:

```rust
fn main() {
    for week in 1..5 {
        println!("Week {week}"); // 1, 2, 3, 4
    }
    for week in 1..=5 {
        println!("Week {week}"); // 1, 2, 3, 4, 5: with `=`, the end counts too
    }
}
```

To count down, turn the range around with `.rev()`:

```rust
fn main() {
    for n in (1..=3).rev() {
        println!("{n}..."); // 3, 2, 1
    }
}
```

If you only want to repeat something and don't need the number, call it `_`: `for _ in 0..3`.

Adding things up needs a variable outside the loop:

```rust
fn main() {
    let mut total = 0;
    for day in 1..=7 {
        total += day * 100;
    }
    println!("{total}"); // 2800
}
```

Use `for` if you know what you're going through, `while` if you only know when to stop, and `loop`
if that turns out in the middle.

> **Curious?** What's that dot in `(1..=3).rev()`? It calls a function that belongs to a value: a
> *method*. Python does the same in `"hi".upper()`. You'll use many of them, and in chapter 5 you
> write your own.

> **Footgun** In C, counting down with an unsigned number, `for (unsigned i = 9; i >= 0; i--)`,
> never ends. Below 0 it jumps to the largest number, so it's always 0 or more. With a range
> there's no counter to get wrong.

## The usual mistake in C

```c,wrong
int main(void) {
    int week[7] = {350, 0, 1200, 480, 0, 950, 700};
    int total = 0;
    for (int i = 0; i <= 7; i++)   // 0 to 7 is eight steps
        total += week[i];
    printf("%d\n", total);
}
# #include <stdio.h>
```

You write the counting yourself, in three places, and `<=` instead of `<` is the classic mistake.
The last step adds something that doesn't belong to `week`. `for i in 0..7` has nothing to get
wrong. (The square brackets are the next page.)
