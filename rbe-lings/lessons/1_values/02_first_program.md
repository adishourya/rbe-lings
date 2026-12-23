# Your first program

```rust
fn main() {
    println!("Hello!");
}
```

- `fn main()` is where every Rust program starts. `fn` means *function*, a named piece of code.
- The braces `{ }` hold what it does. Indentation is only for the reader: unlike in Python, the
  braces count, not the spaces.
- `println!` prints one line. The text goes between double quotes.
- `;` ends the instruction.
- `// like this` is a comment. Rust ignores it.

## Nothing runs until everything is right

Python starts at the top and stops when it reaches a mistake. Rust has a **compiler**: it reads the
whole program first and refuses if anything is wrong, even in a part that would never run. Only
then does it write a program your computer can run by itself.

So you meet mistakes before your users do. This is what one looks like:

```text
error: expected `;`, found `println`
 --> hello.rs:2:23
  |
2 |     println!("Hello!")
  |                       ^ help: add `;` here
3 |     println!("Bye!");
  |     ------- unexpected token
```

First the problem, then file, line and column, then the place itself. Often there's a `help` with
the fix.

> **Curious?** Why the `!` in `println!`? It marks a *macro*: something that looks like a function
> but writes code for you while compiling. That lets it take any number of values and check the
> text in advance. Using one is as easy as calling a function. Writing your own comes in the
> chapter on macros, near the end.

> **In C** the compiler also comes first, and `main` starts the program too. But C accepts a lot of
> suspicious code with only a warning, or with nothing at all. In Rust, code that can't be right is
> an error.
