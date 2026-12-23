# Printing and copying a struct

`println!("{}", tea)` doesn't work for your own struct: Rust doesn't know how you'd like it to
look. Even `{:?}`, the plain form for programmers, isn't there by itself. But you can ask the
compiler to write it for you:

```rust
#[derive(Debug, Clone)]
struct Expense {
    name: String,
    cents: i32,
}

fn main() {
    let tea = Expense { name: String::from("Tea"), cents: 350 };
    println!("{:?}", tea); // Expense { name: "Tea", cents: 350 }
    println!("{tea:#?}"); // the same, spread over several lines

    let mut second = tea.clone();
    second.cents = 400;
    println!("{} {}", tea.cents, second.cents); // 350 400
}
```

`#[...]` is an *attribute*, a note to the compiler about what comes next. `derive` says: "work this
out from the fields". `Debug` gives you `{:?}`, and `Clone` gives you `.clone()`.

> **Curious?** Why doesn't every struct have these? A password shouldn't end up in a log because
> somebody printed a struct, and some things must not exist twice. So you ask for it, with one
> line. What `Debug` and `Clone` really are (*traits*), and how you decide about `{}`, is chapter
> 10.

## The usual mistake in C

```c,wrong
struct expense { char *name; int cents; };

int main(void) {
    struct expense tea = { strdup("Tea"), 350 };
    struct expense second = tea;  // copies the address of "Tea", not the letters
    second.name[0] = 'S';         // so this changes tea as well
    printf("%s\n", tea.name);     // Sea
    free(tea.name);
    free(second.name);            // the same memory, freed twice
}
# #include <stdio.h>
# #include <stdlib.h>
# #include <string.h>
```

`=` copies the struct, and it looks like you have two. They share one name. Freeing it twice
damages the list of free memory, and attackers know how to turn that into control over the program.
In Rust `let second = tea;` *moves*, and only `clone` makes a second one, letters included.
