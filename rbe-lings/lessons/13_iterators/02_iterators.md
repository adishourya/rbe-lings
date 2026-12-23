# Loops you don't have to write

How many times by now have you written "make a new list, go through the old one, push what fits"?
Here's the same as a chain:

```rust
fn main() {
    let prices = vec![350, 0, 1200, 480];

    let with_vat: Vec<i32> = prices
        .iter()
        .filter(|cents| **cents > 0)
        .map(|cents| cents + cents * 21 / 100)
        .collect();
    println!("{with_vat:?}"); // [423, 1452, 580]

    let total: i32 = prices.iter().sum();
    println!("{total}"); // 2030
}
```

- `iter()` starts going through it. What comes along are loans: `&i32`.
- `filter` lets through only what the closure says `true` to.
- `map` turns each item into something else.
- `collect` gathers the results. Say into what: here a `Vec<i32>`.

Read it from top to bottom, one step a line. It says *what* you want, and not how to count.

**Nothing happens until somebody asks for the results.** `map` alone does no work, it only notes
what should be done. `collect`, `sum` or a `for` pull the items through, one by one, with no list
in between. The compiler turns it into a plain loop, so it's just as fast.

> **Curious?** Why `**cents`? The items are `&i32`, and `filter` only borrows them to look:
> `&&i32`. You can also take it apart in the pattern: `.filter(|&&cents| cents > 0)`.

There are three ways to start, as with `for`:

- `.iter()`: looks, gives `&T`
- `.iter_mut()`: changes, gives `&mut T`
- `.into_iter()`: takes, gives `T`

> **In Python**: `[c * 121 // 100 for c in prices if c > 0]`. The same idea, written the other way
> round.

## The usual mistake in C

```c,wrong
int main(void) {
    int prices[] = {350, 0, 1200, 480};
    int kept[4], n = 0;
    for (int i = 0; i <= 4; i++)   // <= instead of <
        if (prices[i] > 0)
            kept[n++] = prices[i];
    printf("%d kept\n", n);
}
# #include <stdio.h>
```

The most common mistake of all, one step too far. An iterator has no `i` to get wrong.
