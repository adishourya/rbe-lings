# One of several: enums

An expense has a category: food, travel or fun. You could use a text, but then "Food", "food" and
"fod" are three categories. An **enum** (from *enumerate*) is a type that lists all its possible
values:

```rust
#[derive(Debug)]
enum Category {
    Food,
    Travel,
    Fun,
}

fn main() {
    let c = Category::Travel;
    println!("{c:?}"); // Travel
}
```

The values are called **variants**. Nothing else can ever be a `Category`.

To decide what to do for each, there's `match`:

```rust
enum Category {
    Food,
    Travel,
    Fun,
}

fn budget(category: Category) -> i32 {
    match category {
        Category::Food => 40000,
        Category::Travel => 15000,
        Category::Fun => {
            println!("Enjoy!");
            10000
        }
    }
}

fn main() {
    println!("{}", budget(Category::Fun));
}
```

`match` tries the lines from top to bottom and takes the first that fits. Like `if`, it has a
value.

**The best part:** a `match` has to cover every variant. If you add `Health` next month, the
compiler shows you every `match` that doesn't know it yet. In a big program, that's a to-do list
for free.

- **Struct:** an expense has a name *and* an amount *and* a date.
- **Enum:** a category is food *or* travel *or* fun.

## The usual mistake in C

```c,wrong,quiet
enum category { FOOD, TRAVEL, FUN };

int budget(enum category c) {
    int cents = 0;
    switch (c) {
        case FOOD:   cents = 40000;       // no break: falls through
        case TRAVEL: cents = 15000; break;
        case FUN:    cents = 10000; break;
    }
    return cents;
}

int main(void) {
    printf("%d\n", budget(FOOD)); // 15000
    printf("%d\n", budget(7));    // 0: a category that doesn't exist
}
# #include <stdio.h>
```

Two classics at once. Without `break`, C runs on into the next case. And an enum in C is a plain
number, so 7 is accepted. A forgotten case gives no error either.
