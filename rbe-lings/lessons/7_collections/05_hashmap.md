# Looking things up: `HashMap`

A `HashMap` finds a value by its key, like Python's dictionary. It isn't always in reach, so it
needs a `use`:

```rust
use std::collections::HashMap;

fn main() {
    let mut prices = HashMap::new();
    prices.insert("tea", 350);
    prices.insert("cake", 405);

    match prices.get("tea") {
        Some(cents) => println!("{cents}"),
        None => println!("we don't have that"),
    }
    println!("{} {}", prices.len(), prices.contains_key("soup")); // 2 false
}
```

Looking up is quick however large it gets. Its type here is `HashMap<&str, i32>`: keys first, then
values. `get` gives an `Option`, of course: the key may not be there.

## Counting

"Add to it, or begin at 0 if it isn't there" is so common that there's a way to say it:

```rust
use std::collections::HashMap;

fn main() {
    let mut count = HashMap::new();
    for word in "tea cake tea tea".split_whitespace() {
        *count.entry(word).or_insert(0) += 1;
    }
    println!("{:?}", count.get("tea")); // Some(3)
}
```

`entry(word)` finds the place for this key, and `or_insert(0)` fills it if it was empty. You get a
`&mut` to the value, so `*... += 1` changes it.

> **Footgun** The order is random, and different each time you run it. (That's on purpose: it stops
> attackers from choosing keys that make it slow.) If the order matters, collect the keys and sort
> them, or use a `BTreeMap`, which keeps them sorted.

## The usual mistake in C

```c,wrong,quiet
int main(void) {
    char input[] = "tea";       // typed by the user
    const char *menu = "tea";
    if (input == menu)          // compares two addresses
        printf("found\n");
    else
        printf("we don't have tea\n");
}
# #include <stdio.h>
```

C has no dictionary, so people write their own, and comparing keys is the first trap. `==` asks if
the two texts are in the same *place*. You need `strcmp(input, menu) == 0`. In Rust `==` compares
the texts.
