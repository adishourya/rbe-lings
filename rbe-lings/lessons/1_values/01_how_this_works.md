# How this course works

You read a short page, then you try it in an exercise. Every page uses only what earlier pages
taught. If something new does show up, a box says what it is and where you'll learn it properly:

> **Curious?** Boxes like this answer the question you're probably asking right now. If the full
> answer comes later, the box names the chapter. You can always read on without it.

> **In C** These show how C does the same thing.

> **Footgun** These show how people got hurt: a real way to shoot yourself in the foot in another
> language (sometimes in Rust), and what Rust does about it.

Many pages end with a small C program like this one. They're written the way people really write
them, they compile, and they're **wrong**. Look for the mistake before you read on:

```c,wrong
int main(void) {
    char name[4] = "tea";
    strcat(name, " and cake"); // there's no room for that
    printf("%s\n", name);
}
# #include <stdio.h>
# #include <string.h>
```

You don't need to know C for this. The point is what goes wrong, and why Rust has the rule you just
read about. (The `#include` lines are left out.)

## An exercise

- `e` opens the file in your editor. Save and close it, and you're back here.
- `s` submits. If something is wrong, start with the **first** error. The rest is often caused by
  it.
- `h` shows a hint. After three failed submits, `v` shows a solution.
- `// TODO` says what to do. `__` marks a blank to fill in.

An error doesn't mean you did badly. In Rust, most of programming is a talk with the compiler.
Many exercises start out broken on purpose, so you learn to read what it says.
