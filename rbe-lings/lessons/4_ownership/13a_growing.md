# When text grows

A move leaves the letters where they are. So what does move them? Growing. A `String` has a *length*
and a *room*, and you can look at both:

```rust
fn main() {
    let mut order = String::with_capacity(12); // empty, with room for 12
    println!("{} {}", order.len(), order.capacity()); // 0 12
    order.push_str("Tea and cake");
    println!("{} {}", order.len(), order.capacity()); // 12 12
    order.push_str(" and jam");
    println!("{} {}", order.len(), order.capacity()); // 20 24
}
```

- **There's room:** the new letters go behind the old ones. The *length* changes, and nothing else.
- **There isn't:** `push_str` asks for a bigger place, brings the letters there, and gives back the
  old one. *Where* and *room* change, too.

The variable `order` stays where it is all the time. So it's the opposite of a move:

| | the variable | the letters |
|---|---|---|
| `let b = a;` | new place | stay |
| `push_str`, with room | stays | stay |
| `push_str`, without | stays | may get a new place |

*May*, because if the memory right behind happens to be free, the place can grow where it is. You
can't know in advance. It's enough that it can happen.

## Now the rule makes sense

```rust,compile_fail
fn main() {
    let mut order = String::from("Tea");
    let first = &order[0..1]; // the address of a letter
    order.push_str(" and cake"); // error: cannot borrow `order` as mutable
    println!("{first}");
}
```

`first` holds an address on the heap. After growing, that place may belong to somebody else. "Many
lookers, or one changer" makes sure that nobody is left with an old address. (What `&order[0..1]` is
exactly comes on the next page.)

> **Curious?** Why 24 and not 20? If it asked for exactly what it needs, it would have to move again
> at the next word. So it takes at least double. That way even a very long text moves only a few
> times. If you know the size beforehand, `with_capacity` saves all of it.
