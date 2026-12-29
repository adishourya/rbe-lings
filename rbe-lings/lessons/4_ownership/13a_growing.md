# What happens when a text grows

When a `String` moves to another variable, its data address stays the same. But when it **grows**, the
data address can change. You can print the length and the capacity:

```rust
fn main() {
    let mut order = String::with_capacity(12); // empty, with a capacity of 12
    println!("{} {}", order.len(), order.capacity()); // 0 12
    order.push_str("Tea and cake");
    println!("{} {}", order.len(), order.capacity()); // 12 12
    order.push_str(" and jam");
    println!("{} {}", order.len(), order.capacity()); // 20 24
}
```

There are two cases:

- **The new letters fit into the capacity.** They're written after the old ones. Only the length changes.
- **They don't fit.** Then `push_str` gets a bigger piece of memory on the heap, moves the letters there,
  and frees the old one. Now the data address and the capacity change, too.

The variable `order` itself stays where it is. So growing is the opposite of a move:

| | variable address | data address |
|---|---|---|
| `let b = a;` | `b` has its own | stays the same |
| `push_str`, and it fits | stays the same | stays the same |
| `push_str`, and it doesn't fit | stays the same | can change |

It *can* change, but doesn't have to: if the memory right after the text happens to be free, the text can
grow without moving. You can't know that in advance.

## This is why there's a rule

```rust,compile_fail
fn main() {
    let mut order = String::from("Tea");
    let first = &order[0..1]; // a reference to the first letter
    order.push_str(" and cake"); // error: cannot borrow `order` as mutable
    println!("{first}");
}
```

`first` is a reference to the first letter, so its data address is on the heap. If `push_str` moved the
text, `first` would still have the old address, and point to freed memory. The rule "many `&`, or one
`&mut`" prevents that. (The next page explains what `&order[0..1]` is.)

> **Curious?** Why is the capacity 24, and not 20? If it were exactly as big as the text, the next word
> would need more memory again. So `String` at least doubles its capacity, and even a very long text only
> moves a few times. If you know how long it will be, make it with `with_capacity`, and it never has to
> move.
