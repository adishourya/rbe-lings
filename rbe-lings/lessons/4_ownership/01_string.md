# Text that grows: `String`

A text in double quotes is part of the program itself. It was fixed when you compiled, so it can't
grow. For text that's put together while the program runs, there's `String`:

```rust
fn main() {
    let mut order = String::from("Tea");
    order.push_str(" and cake");
    println!("{order}"); // Tea and cake
    println!("{}", order.len()); // 12
}
```

`String::from(...)` makes one, and `push_str` adds to the end. Four more that you'll use often:

- `format!("{} x {}", 2, "tea")` works like `println!`, but gives you a `String` instead of
  printing.
- `order.to_uppercase()` gives a new `String` in capitals.
- `String::new()` makes an empty one.
- `order.is_empty()` is true if there's nothing in it.

## Where does it live?

An `i32` always takes 4 bytes, so Rust puts it right into the variable. A `String` can be any size,
and may grow. So its letters go to a big shared area of memory called the **heap**, and the
variable only keeps where they are and how many:

```text
order                          heap
┌──────────────┐               ┌───┬───┬───┬───┬───┐
│ where    ────┼──────────────►│ T │ e │ a │   │   │
│ length   3   │               └───┴───┴───┴───┴───┘
│ room     5   │
└──────────────┘
```

Memory on the heap has to be asked for, and given back when you're done. **Who gives it back, and
when?** This whole chapter is about that one question.

- **C:** you do, by calling `free`. If you forget, or do it twice, you have a bug.
- **Python:** a helper that runs along with your program finds out what's no longer used. That's
  easy for you, but it costs time and memory.
- **Rust:** the compiler works it out from a few rules. Nothing runs along, and you can't forget
  it.

## The usual mistake in C

```c,wrong
int main(void) {
    char order[10] = "tea";
    strcat(order, " and cake");  // needs 13 places
    printf("%s\n", order);
}
# #include <stdio.h>
# #include <string.h>
```

If there isn't enough room, `strcat` writes over whatever comes next. For decades this was the most
common way to break into computers. `push_str` finds a bigger place by itself when the room runs
out.
