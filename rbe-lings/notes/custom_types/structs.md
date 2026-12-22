A struct groups values that belong together and gives each a name. If you know `struct` from C or
`@dataclass` from Python, you already have the idea.

<!-- page -->

### Which of the three kinds?

- **Named fields** (`struct Person { name: String, age: u8 }`): nearly always.
- **Tuple struct** (`struct Metres(f64)`): to give a single value a meaning of its own, so metres
  can't be mixed up with feet. Chapter 11 calls this the *newtype* idiom.
- **Unit struct** (`struct Cpu;`): no data at all. You'll need it when a type is only there to carry
  methods. Rare at first.

### In C

```c
#include <stdlib.h>
struct Point { float x, y; };

void example(void) {
    struct Point p = { .x = 5.2f };          // y silently becomes 0
    struct Point *q = malloc(sizeof *q);     // q->x is garbage until you set it
    free(q);
}
```

### What Rust does differently, and why

- **You must give every field a value.** A forgotten field is a compile error, so when you add one
  later, the compiler shows you every place to update. If you do want defaults, you ask for them:
  `..Default::default()`.
- **Assigning moves.** In C, `b = a` copies the bytes. If the struct holds a pointer to memory, both
  copies now point to it, and freeing both is a bug. In Rust `a` can't be used after the move,
  unless the type is marked `Copy`.
- **`.` works everywhere.** There's no `->`: Rust follows references for you.
- **The compiler may reorder fields** in memory to waste less space. C must keep your order. Write
  `#[repr(C)]` when you share a struct with C code.
- **Methods go in `impl`**, apart from the data. The struct stays what it is in C: only data, with
  no hidden extra fields.
