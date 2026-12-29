Printing is the first place where Rust looks odd: `println!` has a `!`, because it's a macro and not
a function. The `{}` in the text are holes, filled in with the values that follow.

<!-- page -->

### When to use which

- `println!` for normal output, `eprintln!` for errors and progress messages (it writes to stderr).
- `format!` when you want the text as a `String` instead of on the screen.
- `{}` for text meant for users, `{:?}` for yourself while debugging.

### In C

```c
#include <stdio.h>
int main(void) {
    const char *name = "Ada";
    int age = 36;
    printf("%s is %d\n", name, age);
}
```

You have to tell `printf` the type of every value (`%s`, `%d`), and it trusts you. Swap the two
arguments and it prints garbage or crashes. Compilers do warn when the text is a literal, but the
language itself doesn't forbid it.

### Why Rust does it this way

`printf` reads its arguments blindly at run time. Rust functions can't take a varying number of
arguments, so printing is a macro: it reads the format text *while compiling* and checks it. One
`{}` too many, or a value that can't be printed, is a compile error. And `{}` needs no type letter,
since the compiler already knows the type.
