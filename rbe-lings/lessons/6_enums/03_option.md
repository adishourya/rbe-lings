# Maybe nothing: `Option`

In chapter 2, `first_over` gave back 0 for "nothing found", and that was a bad idea. Here's the
reward that was promised. Rust has this enum built in:

```rust,ignore
enum Option<T> {
    Some(T), // there is one, and here it is
    None, // there isn't
}
```

`T` stands for any type. `Option<i32>` means "an `i32`, or nothing". `Some` and `None` can be
written without `Option::`.

```rust
fn first_over(week: &[i32], limit: i32) -> Option<i32> {
    for cents in week {
        if *cents > limit {
            return Some(*cents);
        }
    }
    None
}

fn main() {
    let week = [350, 0, 1200, 480];
    match first_over(&week, 1000) {
        Some(cents) => println!("found {cents}"),
        None => println!("nothing over 10 euro"),
    }
}
```

The type tells everybody that there may be nothing. And you can't forget to check:
`first_over(...) + 1` doesn't compile, because an `Option<i32>` isn't a number. You have to open it
first.

**Rust has no null.** A `String` is always a text, and a `&Expense` always leads to an expense.
Only where it says `Option` can something be missing.

> **Footgun** Tony Hoare put the null reference into a language in 1965, "because it was so easy to
> implement". In 2009 he called it his billion-dollar mistake. Python's `None` is the same: any
> variable may be `None`, and you find out when it breaks.

## The usual mistake in C

```c,wrong
const char *find_name(int id) {
    if (id == 1) return "Ann";
    return NULL; // not found
}

int main(void) {
    const char *name = find_name(2);
    printf("%zu letters\n", strlen(name)); // nobody checked
}
# #include <stdio.h>
# #include <string.h>
```

The first line only says "gives you a text". That it may be `NULL` is in the documentation, if
you're lucky. This crashes. It's one of the most common reasons for a crash in any C program.
