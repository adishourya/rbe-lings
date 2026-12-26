# Why only one may change it

You've seen one reason: if a text has to grow, its letters may move, and everybody who still looks at
the old place looks at nothing. But a number never moves. Why can't two change it, or one look while
another changes it?

Here is a function that adds something twice, in C:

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

Nothing wrong with that. But what if somebody calls it with the same number for both,
`add_twice(&bill, &bill)`? Work it out for yourself: you'll need it in the exercise.

The function is right, if you read it on its own. The call looks harmless, too. Only together they
go wrong, and the two may be in different files, written by different people.

In Rust, that call doesn't compile:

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

So in `add_twice` you can rely on two things:

- **`&i32`: it stays the same** as long as you have it. Whatever happens in between, `*extra` is the
  same number the second time.
- **`&mut i32`: only you** can see or change it at the moment. Nobody is surprised by what you do.

That's what the rule is really for: you can understand a function without knowing who calls it.

> **Curious?** The compiler profits, too. It may read `*extra` once and remember it. A C compiler has
> to fetch it again after every change to `*total`, because the two could be the same.

> **In Python** you may have met this as well: `a.extend(b)` adds a list to another one. Is it a
> problem if `a` and `b` are the same list? You have to look that up, or try.
