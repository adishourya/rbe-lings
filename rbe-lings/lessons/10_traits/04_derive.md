# The promises you get for free

`#[derive(...)]` writes an `impl` of a trait for you, field by field. So these words were traits
all along:

- **`Debug`**: `{:?}`. Give it to nearly everything.
- **`Clone`**: `.clone()` makes a second one.
- **`Copy`**: copied instead of moved, like a number. Only possible if every field is `Copy`, so
  not with a `String` inside.
- **`PartialEq`**: `==` and `!=`. **`Eq`** adds "and it always equals itself", which `f64` can't
  promise.
- **`PartialOrd`**, **`Ord`**: `<`, `>`, and sorting. It compares the first field, then the
  second...
- **`Hash`**: can be a key in a `HashMap`, together with `Eq`.
- **`Default`**: `Type::default()`, with 0, "" and empty lists.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Date {
    year: i32,
    month: i32,
    day: i32,
}

fn main() {
    let a = Date { year: 2026, month: 12, day: 24 };
    let b = Date { year: 2026, month: 3, day: 1 };
    let c = a; // copied, since it's Copy
    println!("{} {}", a == c, b < a); // true true

    let mut dates = vec![a, b];
    dates.sort(); // needs Ord
    println!("{:?}", dates.first());
}
```

It works because the year is the first field. With the day first, 1 December would come before 24
March.

**Should everything be `Copy`?** For small, plain values such as a date or a point: yes. It's a
promise, though. If you add a `String` later, it can't be `Copy` any more, and code that relied on
it breaks.

> **Curious?** Why is it called `PartialEq`, "partly equal"? Because of `f64`. It has a value "not
> a number" (for 0.0 / 0.0), and that isn't equal to anything, not even to itself. It's the rule
> for decimals in every language. Rust just doesn't hide it, so `sort()` doesn't work on a list of
> `f64` without saying more.

## The usual mistake in C

```c,wrong,quiet
struct item { char kind; int cents; };

int main(void) {
    struct item a, b;
    memset(&a, 0x00, sizeof a); memset(&b, 0xFF, sizeof b);
    a.kind = b.kind = 'T'; a.cents = b.cents = 350;
    // `a == b` doesn't exist in C, so:
    printf("%s\n", memcmp(&a, &b, sizeof a) == 0 ? "same" : "different");
}
# #include <stdio.h>
# #include <string.h>
```

It prints "different". Between `kind` and `cents` are three unused bytes, and `memcmp` compares
those as well. `PartialEq` compares the fields.
