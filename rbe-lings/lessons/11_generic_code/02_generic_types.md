# Types with a placeholder

A struct can leave a type open, too. Here's a list that remembers only the last few things,
whatever they are:

```rust
struct History<T> {
    items: Vec<T>,
    room: usize,
}

impl<T> History<T> {
    fn new(room: usize) -> Self {
        Self { items: Vec::new(), room }
    }

    fn add(&mut self, item: T) {
        if self.items.len() == self.room {
            self.items.remove(0);
        }
        self.items.push(item);
    }

    fn latest(&self) -> Option<&T> {
        self.items.last()
    }
}

fn main() {
    let mut prices = History::new(2);
    prices.add(350);
    prices.add(400);
    prices.add(450);
    println!("{:?} {}", prices.latest(), prices.items.len()); // Some(450) 2
}
```

`impl<T> History<T>`: the first `<T>` introduces the placeholder, the second uses it. It reads "for
every type `T`, this is what a `History` of `T` can do".

If some methods need more from `T`, give them their own block. Then they exist only for types that
fit:

```rust
struct Pair<T> {
    a: T,
    b: T,
}

impl<T: PartialOrd> Pair<T> {
    fn larger(&self) -> &T {
        if self.a > self.b { &self.a } else { &self.b }
    }
}

fn main() {
    println!("{}", Pair { a: 3, b: 9 }.larger());
}
```

Don't begin with this. Write it for the one type you need. When you want the same thing for a
second type, put in the `T`.

## The usual mistake in C

```c,wrong,quiet
void print_all(void **items, int n) { // "pointers to anything"
    for (int i = 0; i < n; i++)
        printf("%s\n", (char *)items[i]);
}

int main(void) {
    int price = 350;
    void *items[] = { "tea", &price }; // a text and a number
    print_all(items, 2);
}
# #include <stdio.h>
```

`void *` can point to anything, and so the compiler can't help any more. The number 350 is read as
letters: 94 is `^`, the next is 1, then a zero that happens to stop it. With a larger number it
runs on through memory. A `Vec<T>` knows what's in it.
