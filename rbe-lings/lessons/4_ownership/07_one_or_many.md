# The rule: many lookers, or one changer

At any moment you may have

- as many `&` as you like, **or**
- exactly one `&mut`,

but not both. This doesn't compile:

```rust,compile_fail
fn main() {
    let mut order = String::from("Tea");
    let first_look = &order;
    order.push_str(" and cake"); // error: cannot borrow `order` as mutable because it is
                                 //        also borrowed as immutable
    println!("{first_look}");
}
```

## What could go wrong here?

Look at the picture from the first page again. If there's no room left for " and cake", `push_str`
moves all the letters to a bigger place and gives the old one back. `first_look` would still point
to the old place, where something else may be by now.

> **Footgun** Python has a milder form. If you remove things from a list while a `for` goes through
> it, it skips some without a word. In Rust the loop is a looker, so removing doesn't compile.

## A loan ends at its last use

It isn't the closing brace that counts, but the last line that uses it. So often you only have to
swap two lines:

```rust
fn main() {
    let mut order = String::from("Tea");
    let first_look = &order;
    println!("{first_look}"); // the last use: the loan is over
    order.push_str(" and cake"); // so this is fine
    println!("{order}");
}
```

> **Curious?** Isn't this too strict, if my program does only one thing at a time? Sometimes, yes.
> The compiler turns down a few programs that would have worked. In exchange, this same rule makes
> programs safe that do several things at once. You'll see that in the chapter on threads.

## The usual mistake in C

```c,wrong
int main(void) {
    char *order = strdup("tea");
    char *first = order;                   // points at the t
    order = realloc(order, 1000);          // more room: it may move
    strcat(order, " and cake");
    printf("%c\n", *first);                // the old place
    free(order);
}
# #include <stdio.h>
# #include <stdlib.h>
# #include <string.h>
```

It usually works, until one day the text gets a little longer and has to move. It's among the
hardest bugs to find, because the line that crashes isn't the line that's wrong.
