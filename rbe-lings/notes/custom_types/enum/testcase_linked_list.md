A list is either **empty**, or **one element followed by another list**. There's that "or", so it's
an enum. `Box` is new here: it's a pointer to a value on the heap, like a pointer from `malloc` that
frees itself.

<!-- page -->

### When to use it

Almost never as a list! Take a `Vec`. Its elements lie next to each other in memory, which
processors like far better. The page is here for the *pattern*: a type that contains itself. You do
need that for trees: folders within folders, comments with replies, `1 + (2 * 3)`.

### In C

```c
#include <stdlib.h>
struct Node { int value; struct Node *next; };    // next == NULL means: the end

int first(struct Node *list) {
    return list->value;                           // crashes if the list is empty
}
```

### What Rust does differently, and why

- **The end is a case of its own, `Nil`,** and not a pointer that happens to be null. `match` makes
  you handle it.
- **`Box` is needed.** Without it a list would contain a list that contains a list, and its size
  would be infinite. A pointer always has the same size. C has the same rule; there you write `*`.
- **No `free`.** Every `Box` has one owner. When the list goes, each node frees the next.

One owner per node is also why a *doubly* linked list is hard in Rust: each node would have two.
That's a known price of the ownership rules. Chapters 21 and 22 show ways to do it.
