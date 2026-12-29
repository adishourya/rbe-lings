# Why only one `&mut`?

You've seen one reason: when a text grows it can get a new data address, and references to the old text
would be wrong. But a number never moves in memory. So why can't two references change it, or one read
it while the other changes it?

Here's a C function that adds a number twice:

```c,wrong quiet
void add_twice(int *total, const int *extra) {
    *total += *extra;
    *total += *extra;
}

int main(void) {
    int bill = 100, tip = 10;
    add_twice(&bill, &tip);
    printf("%d\n", bill);       // 120, as expected
}
# #include <stdio.h>
```

That works. But what if somebody calls it with the same number for both parameters,
`add_twice(&bill, &bill)`? Work out the result yourself: you'll need it in the exercise.

The function looks right, and so does the call. The result is only wrong when the two come together. And
they may be in different files, written by different people.

In Rust that call doesn't compile:

```rust,compile_fail
fn add_twice(total: &mut i32, extra: &i32) {
    *total += *extra;
    *total += *extra;
}

fn main() {
    let mut bill = 100;
    add_twice(&mut bill, &bill); // error: cannot borrow `bill` as immutable because it is
                                 //        also borrowed as mutable
}
```

So inside `add_twice` you can rely on two things:

- **`extra: &i32`**: the number doesn't change as long as you have this reference. `*extra` is the same
  in both lines.
- **`total: &mut i32`**: nobody else can read or change this number as long as you have this reference.

That's the point of the rule: you can understand a function without knowing how it's called.

> **Curious?** It makes programs faster, too. The compiler may read `*extra` once and reuse it. A C
> compiler has to read it again after each change of `*total`, because the two could be the same number.

> **In Python** you may know this problem from lists: `a.extend(b)` adds the items of `b` to `a`. What
> happens if `a` and `b` are the same list? You have to look it up, or try it.
