How does a closure get hold of the variables around it? In Python it just shares them. In Rust
that's a question of ownership: does it look at them, change them, or take them along?

<!-- page -->

### What you need to know

The compiler picks the mildest way that works: borrow with `&`, else with `&mut`, else take it. You
only step in with `move`, which means "take everything along". You need it when the closure outlives
the function:

- for `thread::spawn`;
- when you return a closure.

### In C, and why Rust differs

The `void *user_data` of C may point to a local variable. If the callback runs after the function
has returned, that variable is gone and you read garbage. It often works while testing.

The same mistake in Rust gives "closure may outlive the current function", with the advice to add
`move`. So the three kinds of capture aren't a complication for its own sake. The compiler has to
know who owns what to catch this bug.
