# Moving a value into a function

A call works like `let`: the `String` moves into the parameter.

```rust,compile_fail
fn print_loud(text: String) {
    println!("{}!", text.to_uppercase());
} // `text` ends here, and the String with it

fn main() {
    let order = String::from("Tea");
    print_loud(order);
    println!("{order}"); // error: borrow of moved value: `order`
}
```

We only wanted to print `order`, but now it's gone. The parameter `text` became its owner, and the
`String` was dropped at the end of `print_loud`.

A function can return the `String`, and so make the caller the owner again:

```rust
fn add_cake(mut order: String) -> String {
    order.push_str(" and cake");
    order
}

fn main() {
    let order = String::from("Tea");
    let order = add_cake(order); // move it in, and get it back
    println!("{order}"); // Tea and cake
}
```

(`mut` before a parameter means that the function may change it.)

That works, but it's a lot of moving back and forth. The next page shows a simpler way: the function
only borrows the value.

## When should a function take ownership?

When it **keeps** the value or uses it up. A function that adds an expense to a list has to own that
expense, because it stays in the list. And you can see this in the call: after `save(order)`, you can't
use `order` any more.

## The usual mistake in C

```c,wrong
void print_order(char *order) {
    printf("%s\n", order);
    free(order);              // "I'm the last one who needs it"
}

int main(void) {
    char *order = strdup("tea");
    print_order(order);
    print_order(order);       // not quite
}
# #include <stdio.h>
# #include <stdlib.h>
# #include <string.h>
```

The line `print_order(char *order)` doesn't tell you that the function frees the text. You have to
read the documentation, and hope it's right. In Rust the parameter's type tells you: with `String` the
function takes ownership, and with `&String` (next page) it doesn't.
