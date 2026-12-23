# Values that belong together: structs

At the end of chapter 4, an expense was loose pieces: a date, a name, an amount. Each function
needed all three, in the right order. A **struct** makes them one thing, with a name for every
part:

```rust
struct Expense {
    name: String,
    cents: i32,
}

fn main() {
    let mut tea = Expense {
        name: String::from("Tea"),
        cents: 350,
    };
    tea.cents += 50; // needs `let mut`, as always
    println!("{}: {}", tea.name, tea.cents); // Tea: 400
}
```

`struct Expense { ... }` describes the type and makes nothing yet.
`Expense { name: ..., cents: ... }` makes one. The parts are called **fields**. You must fill in
all of them.

If a variable has the same name as the field, once is enough:

```rust
struct Expense {
    name: String,
    cents: i32,
}

fn expense(name: &str, cents: i32) -> Expense {
    let name = String::from(name);
    Expense { name, cents } // short for name: name, cents: cents
}

fn main() {
    println!("{}", expense("Cake", 405).cents);
}
```

**Tuple or struct?** A tuple is fine for two values that you take apart right away. As soon as
you'd wonder what `.1` was again, make a struct.

A struct owns its fields. Give the struct away, and `name` goes with it. When the struct ends,
`name` is cleaned up too.

## The usual mistake in C

```c,wrong,quiet
struct expense { const char *name; int cents; };

int main(void) {
    struct expense *tea = malloc(sizeof *tea);
    tea->name = "Tea";                 // and cents? Forgotten.
    printf("%d\n", tea->cents + 100);  // whatever was in that memory
}
# #include <stdio.h>
# #include <stdlib.h>
```

This compiles without a word. Often the memory happens to be zero, so your tests pass. When someone
adds a field to a struct, every place that makes one has this problem. In Rust, each of those
places stops compiling until you've filled in the new field.
