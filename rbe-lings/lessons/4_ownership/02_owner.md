# Every value has an owner

Rust decides when to free memory with two rules:

1. Every value has one **owner**: the variable that holds it.
2. When the owner goes out of scope, the value is freed.

A variable goes out of scope at the closing brace of its block, as you saw in chapter 1:

```rust
fn main() {
    {
        let order = String::from("Tea");
        println!("{order}");
    } // `order` ends here, and its memory is given back

    println!("The text is gone, and nobody had to think of it.");
}
```

The compiler adds the code that frees the memory at that brace, as if you had written it yourself. So
nothing has to look for unused memory while the program runs. Rust calls this **dropping** a value.

Dropping isn't only about memory. A file is closed when its variable is dropped, and so is a network
connection.

> **Curious?** Can I see when a value is dropped? Yes, a type can run code of its own at that moment.
> That's `Drop`, in chapter 14.

## The usual mistake in C

```c,wrong
int print_order(int cups) {
    char *order = malloc(100);     // ask for memory
    if (cups == 0)
        return 0;                  // and here? Never given back
    sprintf(order, "%d x tea", cups);
    printf("%s\n", order);
    free(order);                   // give it back
    return cups;
}

int main(void) {
    print_order(2);
    print_order(0);
}
# #include <stdio.h>
# #include <stdlib.h>
```

If a function can return in three places, you need `free` before all three. Forget one, and the
program uses more and more memory: a *memory leak*. In Rust the value is dropped wherever the function
returns.
