When a program grows, you put things that belong together in one place and hide the details. A
module is a named box for functions and types. By default everything in it is private.

<!-- page -->

### When to use it

Make a module once you can name a topic: `parsing`, `billing`. Not for each struct, as is usual in
Java. Start in one file, and split when scrolling gets annoying.

### In C, and why Rust differs

C has no modules, only files. `#include` pastes the text of one file into another. That leads to
include guards, headers that must come in the right order, and names that collide, so that libraries
put a prefix on everything (`png_read_image`).

In Rust, `mod` builds a tree of names, and the compiler knows the whole tree. Nothing is pasted,
order doesn't matter, and two modules may both have a `read`.

A difference from Python: a file isn't automatically a module. You have to announce it with `mod
billing;`. That way, a stray file in the folder is never part of your program by accident.
