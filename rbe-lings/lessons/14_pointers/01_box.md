# A value on the heap: `Box`

A folder contains files and other folders. Written down as you'd think of it:

```rust,compile_fail
enum Item {
    File(u64),
    Folder(Item, Item), // error: recursive type `Item` has infinite size
}
# fn main() {}
```

How many bytes does an `Item` need? Room for two `Item`s, each with room for two `Item`s... it
never ends. Every variable needs a known size.

A `Box` puts the value on the heap, and keeps only its address. An address always has the same
size:

```rust
enum Item {
    File(u64),
    Folder(Box<Item>, Box<Item>),
}

fn size(item: &Item) -> u64 {
    match item {
        Item::File(bytes) => *bytes,
        Item::Folder(a, b) => size(a) + size(b),
    }
}

fn main() {
    let photos = Item::Folder(Box::new(Item::File(300)), Box::new(Item::File(500)));
    let all = Item::Folder(Box::new(photos), Box::new(Item::File(20)));
    println!("{}", size(&all)); // 820
}
```

A `Box` owns what's inside. When it ends, that's cleaned up too, with everything below it. It's
used almost like the value itself: `size(a)` takes the `&Box<Item>` as an `&Item`, and `*my_box`
gets you the value.

You need one for types that contain themselves, and for the next page. **Otherwise you don't:** a
`Vec` or `String` already keeps its content on the heap.

## The usual mistake in C

```c,wrong
struct node { int value; struct node *next; };

struct node *add(struct node *rest, int value) {
    struct node *n = malloc(sizeof *n);
    n->value = value; n->next = rest;
    return n;
}

int main(void) {
    struct node *list = add(add(NULL, 2), 1);
    for (struct node *n = list; n != NULL; n = n->next)
        free(n); // and then n->next is read from what was just freed
}
# #include <stdlib.h>
```

This loop looks perfectly reasonable, and it's in countless programs. It often works, because the
old memory usually still has the old content. You have to save `next` before you `free`. With a
`Box` there's nothing to write: the list cleans itself up.
