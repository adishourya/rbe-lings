A `for` loop in Rust works like Python's: it goes through things one by one. C's version with three
parts between the brackets doesn't exist.

<!-- page -->

### Which one: `iter`, `iter_mut` or `into_iter`?

| You write | You get | Afterwards the list is |
| --- | --- | --- |
| `for x in &list` | `&T`, to look at | still yours |
| `for x in &mut list` | `&mut T`, to change | still yours |
| `for x in list` | `T`, to keep | used up |

Use the first unless you need another.

### In C

```c
void clear(int *xs, int n) {
    for (int i = 0; i <= n; i++)     // <= instead of <: one too far
        xs[i] = 0;
}
```

### Why Rust does it this way

Most C loops only want "every element". You then manage a counter, a limit and a step yourself, and
each can be wrong. Rust's `for` asks the list for the next element until there are none left, so you
can't go one too far.

It's not slower. The compiler usually turns it into the same machine code as the C loop, and leaves
out the bounds check, since it can see that every access is valid.

"Used up" in the table's last row isn't something Python or C has. It follows from ownership:
whoever takes the elements out of the list owns them, and the list is gone. More on that in chapter
12.
