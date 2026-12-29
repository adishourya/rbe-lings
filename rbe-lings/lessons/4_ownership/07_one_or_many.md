# The rule: many `&`, or one `&mut`

At any moment, a value can have

- any number of `&` references, **or**
- exactly one `&mut` reference,

but not both. So this doesn't compile:

```rust,compile_fail
fn main() {
    let mut order = String::from("Tea");
    let first_look = &order;
    order.push_str(" and cake"); // error: cannot borrow `order` as mutable because it is
                                 //        also borrowed as immutable
    println!("{first_look}");
}
```

`first_look` is a `&` reference. `push_str` changes `order`, so it needs a `&mut` reference. And
`first_look` is still used after that, in the last line.

## What could go wrong here?

If the text needs more memory than its capacity, `push_str` gets a bigger piece of memory, moves the
text there, and frees the old one. The data address of `order` changes. A reference to the old text
would then point to freed memory. The rule makes sure this can't happen.

> **Footgun** Python has a milder form of this. If you remove things from a list while a `for` loop
> goes through it, the loop skips some of them without telling you. In Rust the loop borrows the list
> with `&`, so removing something doesn't compile.

## A borrow ends where it's last used

A reference counts only until the **last line that uses it**, not until the closing brace. So often it's
enough to swap two lines:

```rust
fn main() {
    let mut order = String::from("Tea");
    let first_look = &order;
    println!("{first_look}"); // its last use: the borrow ends here
    order.push_str(" and cake"); // so this is fine
    println!("{order}");
}
```

> **Curious?** Isn't this rule too strict for a program that does only one thing at a time? Sometimes it
> is, and the compiler rejects a few programs that would have worked. But the same rule also makes
> programs safe that do several things at once. You'll see that in the chapter on threads.

## The usual mistake in C

```c,wrong
int main(void) {
    char *order = strdup("tea");
    char *first = order;                   // points to the t
    order = realloc(order, 1000);          // more memory: the text may move
    strcat(order, " and cake");
    printf("%c\n", *first);                // the old address
    free(order);
}
# #include <stdio.h>
# #include <stdlib.h>
# #include <string.h>
```

Often this seems to work, because `realloc` doesn't always move the text. Then one day it does, and
`first` points to freed memory. Such bugs are hard to find: the line that crashes (`*first`) isn't the
line that caused it (`realloc`).
