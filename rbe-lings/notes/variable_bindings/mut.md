In Python and C every variable can change unless you do something about it. In Rust it's the other
way round: nothing changes unless you write `mut`.

<!-- page -->

### When to use it

Start without `mut`. Add it when you really do change the value: a counter, a buffer you fill, a
list you build. The compiler tells you both when it's missing and when you don't need it.

### In C

It exists, but backwards: you add `const` to things that *don't* change.

```c
void f(const int *p) {
    *(int *)p = 5;              // const removed with a cast: compiles
}
```

`const` is optional, so most code leaves it out, and then its absence tells you nothing.

### Why Rust does it this way

Most variables never change after they're set. If that's the default, `mut` becomes *information*:
when reading, you only need to keep an eye on the few that are marked.

There's a deeper reason. In Rust, whether something may change is tied to who else can see it.
`&mut` means "I may change this, and nobody else is looking at it right now". The whole of
borrowing, in chapter 12, is built on that.
