A public struct can still have private fields. Then others can use the type, but only through its
functions.

<!-- page -->

### When to use it

- **Private fields** if there's a rule to protect: a percentage stays below 100, a list stays
  sorted. Then the only way in is a constructor that checks.
- **Public fields** if any combination is fine, such as the x and y of a point.

### In C, and why Rust differs

In C you get this with an *opaque type*: the header only says `struct User;` and the fields are in
the `.c` file. It works, but outsiders then don't know the size, so every value has to be allocated
with `malloc` and used through a pointer. In Rust the compiler knows the size but refuses access. So
a type with private fields can live on the stack as well.

An enum's cases are always public when the enum is: you can't `match` on something with secret
cases.
