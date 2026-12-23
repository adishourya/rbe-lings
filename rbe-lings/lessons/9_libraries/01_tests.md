# Tests

So far this course tried out your functions behind the scenes. Now you do it yourself. A test is a
function that checks another one:

```rust
fn with_vat(net: i32) -> i32 {
    net + net * 21 / 100
}

#[test]
fn vat_is_added() {
    assert_eq!(with_vat(1000), 1210);
    assert!(with_vat(1) >= 1);
}

fn main() {
    println!("{}", with_vat(1000));
}
```

- `#[test]` marks it. `cargo test` runs all of them, and your normal program doesn't contain them.
- `assert_eq!(a, b)` panics if the two differ, and shows both. `left` is the first, `right` the
  second.
- `assert!(condition)` panics if it's false.

A test that panics has failed. That's all there is to it.

Tests usually live at the bottom of the file they test, in a module of their own:

```rust
fn with_vat(net: i32) -> i32 {
    net + net * 21 / 100
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*; // everything from the file above

    #[test]
    fn nothing_stays_nothing() {
        assert_eq!(with_vat(0), 0);
    }
}
```

`#[cfg(test)]` means "only compile this for testing". `super` is one step up, as in chapter 3, so a
test can also reach private functions.

**What's worth testing?** The edges: nothing, one, exactly at the limit, just past it. And every
bug you fix. Write a test that shows the bug first, and it can't come back unnoticed.

From here on you'll see the tests in the exercises.

## The usual mistake in C

```c,wrong,quiet
# #define NDEBUG
# #include <assert.h>
# #include <stdio.h>
int left = 3;
int take_one(void) { return left--; }

int main(void) {
    assert(take_one() > 0); // checks AND does the work
    printf("%d\n", left);   // 2 while testing, 3 for your customers
}
```

In C, `assert` disappears from the finished program (with `-DNDEBUG`), together with anything you
did inside it. Rust's `assert!` always stays. If you do want one that disappears, it's called
`debug_assert!`.
