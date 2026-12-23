# Functions take things too

Calling a function works like `let`: the value moves into the parameter.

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

We only wanted to print it, and now it's gone. The function owned it, and cleaned up at its end.

A function can give it back:

```rust
fn add_cake(mut order: String) -> String {
    order.push_str(" and cake");
    order
}

fn main() {
    let order = String::from("Tea");
    let order = add_cake(order); // give it away, and get it back
    println!("{order}"); // Tea and cake
}
```

(`mut` before a parameter lets the function change what it now owns.)

That works, but it's clumsy, like selling your car to a friend for the weekend and buying it back
on Monday. The next page is about lending.

## When is taking it right?

If the function **keeps** the value, or uses it up. A function that puts an expense in a list has
to own it from then on. And the caller can see it: after `save(order)`, `order` is gone.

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

Nothing in `print_order(char *order)` says that it cleans up. You have to read the documentation
and hope that it's right. In Rust the first line tells you: `String` takes it, and `&String` (next
page) doesn't.
