Sometimes a value really does have several owners: a picture that appears in three documents. `Rc`
counts how many there are, and cleans up when the last one goes.

<!-- page -->

### When to use it

Only if you can't say who the *one* owner is, or who will be done last. First try:

1. one owner, and `&` for the rest;
2. a `Vec` with everything, and positions in it (`usize`) instead of pointers;
3. only then `Rc`.

You can only *read* what's inside. To change it you need `Rc<RefCell<T>>` (chapter 21).

### In C and Python, and why Rust differs

Python does this for *every* value: each has a counter, which is why it "just works". In C you'd
write `retain()` and `release()` yourself, and calling one of them too often or not often enough is
a bug that's very hard to find.

In Rust `clone()` adds one and `Drop` takes one away, so the count is always right. But you ask for
it, and only pay where you use it. There's one weakness, as in every counting system: two values
pointing at each other never reach zero. `Weak` is meant for that.
