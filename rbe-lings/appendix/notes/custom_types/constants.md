Two ways to give a fixed value a name for the whole program. `const` is a value the compiler fills
in wherever you use it. `static` is one place in memory that exists for as long as the program runs.

<!-- page -->

### When to use which

- `const` nearly always: `const MAX_LOGIN_ATTEMPTS: u32 = 3;`
- `static` when there must be exactly *one* of it, with a fixed address: a large table, or a counter
  shared by the whole program (an atomic or a `Mutex`).

### In C

```c
#define MAX_ATTEMPTS 3          // pasted in as text, has no type
static const int max_attempts = 3;
int counter = 0;                // global: any function, any thread may change it
```

### Why Rust does it this way

`#define` replaces text before the compiler looks, which causes surprises: with `#define TOTAL 1 +
2`, `TOTAL * 2` is 5. A `const` is a real value with a type.

A changeable global is the more serious matter. Two threads could change it at the same time, and
the compiler couldn't see it. So `static mut` needs `unsafe`, and you'll hardly ever want it. The
normal way is a `static` holding an atomic or a `Mutex`, which are safe to change from several
threads.
