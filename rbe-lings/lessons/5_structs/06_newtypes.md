# A name for a number

```rust
struct Cents(i32);
struct Days(i32);

fn per_day(total: Cents, days: Days) -> Cents {
    Cents(total.0 / days.0)
}

fn main() {
    let each = per_day(Cents(27000), Days(3));
    println!("{}", each.0); // 9000
}
```

A struct may have fields without names. You reach them by position, like in a tuple. With a single
field it's a trick worth knowing: `Cents` and `Days` are both an `i32` inside, but
`per_day(Days(3), Cents(27000))` doesn't compile. It costs nothing at run time, because the wrapper
is gone after compiling.

> **Footgun** In 1999 the Mars Climate Orbiter was lost, a spacecraft of over 100 million dollars.
> One program gave out a thrust in pounds, the other read it as newtons. Both were just numbers.

## The usual mistake in C

```c,wrong,quiet
typedef int cents;
typedef int days;

cents per_day(cents total, days n) { return total / n; }

int main(void) {
    printf("%d\n", per_day(3, 27000)); // swapped: prints 0
}
# #include <stdio.h>
```

`typedef` looks like it makes a new type, but it's only a second name for `int`. The compiler
doesn't mind that they're swapped.
