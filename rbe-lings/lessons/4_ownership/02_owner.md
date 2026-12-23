# Every value has an owner

The rule Rust uses is short:

1. Every value has one **owner**: the variable that holds it.
2. When the owner goes out of scope, the value is cleaned up.

"Out of scope" is the closing brace you know from chapter 1:

```rust
fn main() {
    {
        let order = String::from("Tea");
        println!("{order}");
    } // `order` ends here, and its memory is given back

    println!("The text is gone, and nobody had to think of it.");
}
```

The compiler puts the cleaning up at that brace. It's in the finished program as if you had written
it yourself, so nothing has to search for garbage while the program runs. Rust calls this
*dropping* a value.

It works for more than memory: files get closed and network connections end in the same way.

> **Curious?** Can I look at it when something is dropped? Yes, a type can run its own code at that
> moment. That's `Drop`, in chapter 14.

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

If a function returns in three places, you need `free` in all three. Forget one, and the program
takes more and more memory: a *leak*. In Rust, the closing brace does it, wherever you leave.
