# Text that can grow: `String`

Text in double quotes is part of the program itself. It's fixed when you compile, so it can't grow.
For text that you put together while the program runs, there's `String`:

```rust
fn main() {
    let mut order = String::from("Tea");
    order.push_str(" and cake");
    println!("{order}"); // Tea and cake
    println!("{}", order.len()); // 12
}
```

`String::from(...)` makes a `String`, and `push_str` adds text to its end. Four more things you'll use
often:

- `format!("{} x {}", 2, "tea")` works like `println!`, but gives you a `String` instead of printing.
- `order.to_uppercase()` gives you a new `String` in capitals.
- `String::new()` makes an empty `String`.
- `order.is_empty()` is true if there are no letters in it.

## Where is the text stored?

An `i32` always takes 4 bytes, so the number is stored right in the variable. The text of a `String`
can have any length, and can grow. So it's stored somewhere else, in a big area of memory called the
**heap**. The variable `order` stores three numbers about it:

```text
order                          heap
┌──────────────┐               ┌───┬───┬───┬───┬───┐
│ address  ────┼──────────────►│ T │ e │ a │   │   │
│ length   3   │               └───┴───┴───┴───┴───┘
│ capacity 5   │
└──────────────┘
```

- **address**: where in memory the text begins. We'll call this the **data address** of `order`.
- **length**: how many bytes the text has now.
- **capacity**: how many bytes fit before `order` needs more memory.

A program has to ask for memory on the heap, and give it back when it's no longer needed. **Who gives
it back, and when?** Most of this chapter follows from that question.

- **C:** you do, by calling `free`. If you forget it, or do it twice, you have a bug.
- **Python:** while your program runs, Python keeps track of what's still in use, and frees the rest.
  That's easy for you, but it costs time and memory.
- **Rust:** the compiler works it out from a few rules. Nothing extra runs with your program, and you
  can't forget it.

## The usual mistake in C

```c,wrong
int main(void) {
    char order[10] = "tea";
    strcat(order, " and cake");  // needs 13 bytes
    printf("%s\n", order);
}
# #include <stdio.h>
# #include <string.h>
```

`order` has 10 bytes, and the new text needs 13. `strcat` doesn't check that. It writes over whatever
comes next in memory. For decades this was the most common way to break into computers. `push_str`
does check, and gets more memory if the text doesn't fit.
