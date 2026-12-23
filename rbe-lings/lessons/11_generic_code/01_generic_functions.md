# One function for many types

`highest` for a list of `i32`, another for `f64`, and a third for dates: the same code each time,
only the type is different. Put a placeholder there:

```rust
fn highest<T: PartialOrd>(list: &[T]) -> Option<&T> {
    let mut best = list.first()?;
    for item in list {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

fn main() {
    println!("{:?}", highest(&[3, 9, 4])); // Some(9)
    println!("{:?}", highest(&[2.5, 1.5])); // Some(2.5)
    println!("{:?}", highest(&["tea", "cake"])); // Some("tea")
}
```

`<T: PartialOrd>` reads: "for any type `T` that can be compared". `T` is a name you choose, usually
one capital letter. What follows the colon is the *bound*: the promise that `T` must keep.

**Why must I say `PartialOrd`?** Without it, `item > best` doesn't compile: what if somebody calls
it with a type that has no order? With the bound, your function is checked once, for all types, and
the caller is told right away if a type doesn't fit.

You've been using such types for a while: `Vec<T>`, `Option<T>`, `HashMap<K, V>`.

> **Curious?** Does that make it slow? No. For each type you use, the compiler makes a separate
> version, as if you'd written it by hand. It costs compile time and a larger program, not speed.
> In Python, every `>` looks up at run time what it should do.

## The usual mistake in C

```c,wrong,quiet
#define MAX(a, b) ((a) > (b) ? (a) : (b))

int main(void) {
    int cups = 5;
    int most = MAX(cups++, 3); // becomes ((cups++) > (3) ? (cups++) : (3))
    printf("%d %d\n", most, cups); // 6 7
}
# #include <stdio.h>
```

C has no placeholders for types, so people use a macro that pastes text. `cups++` is pasted twice
and happens twice. The answer should be 5 and 6.
