# Printing neatly

After a colon in the gap you can say how the value should look:

```rust
fn main() {
    let item = "Tea";
    let price = 3.5;
    println!("[{item:>8}]"); // [     Tea]   8 wide, to the right
    println!("[{item:<8}]"); // [Tea     ]   8 wide, to the left
    println!("[{price:.2}]"); // [3.50]       2 decimals
    println!("[{price:>8.2}]"); // [    3.50]   both
    println!("[{:02}]", 7); // [07]         2 wide, filled up with zeros
}
```

Python's f-strings use almost the same signs. `print!`, without `ln`, stays on the same line.

With whole cents, division and `%` give you euros without a decimal number anywhere:

```rust
fn main() {
    let cents = 1205;
    println!("{}.{:02}", cents / 100, cents % 100); // 12.05
}
```

> **Footgun** Without the `02` that prints `12.5`: a different price. Try it with a small remainder
> whenever you print money or a time.

## The usual mistake in C

```c,wrong,quiet
int main(void) {
    char name[] = "Ann %x %x %x"; // typed in by a visitor
    printf(name);                 // the name is taken for a pattern
    printf("\n");
}
# #include <stdio.h>
```

It prints `Ann` and then numbers from the program's memory, because `printf` looks for values that
nobody gave it. With `%n` in the name it even *writes* to memory. For years this was a way to break
into programs. In Rust the text with the gaps must stand right there in the code, and the compiler
checks each gap against its value.
