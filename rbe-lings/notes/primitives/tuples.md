A tuple is a few values travelling together, just like in Python. The types may differ, and the
number of values is fixed.

<!-- page -->

### When to use it

- To **return two or three things** from a function: `(min, max)`.
- For pairs that exist only briefly, such as `(index, value)` in a loop.

Once you find yourself wondering "was `.0` the width or the height?", make it a struct with names.

### In C

C has no tuples. To return two values you pass pointers for the results, or define a struct just for
that:

```c
void min_max(const int *xs, int n, int *min, int *max);
```

From the call `min_max(xs, n, &a, &b)` you can't tell which arguments go in and which come out.

### Why Rust does it this way

With tuples, results are always on the right of the `->`, and arguments go in. The empty tuple `()`
is C's `void`, except that it's a real type with one value. That saves special rules: a function
that returns nothing still returns something, `()`, so generic code works with it too.
