A method is a function that belongs to a type: `rect.area()` instead of `area(rect)`. The first
parameter, `self`, tells you what it does with the value.

<!-- page -->

### When to use which

- `&self`: it only looks. Most methods.
- `&mut self`: it changes the value.
- `self`: it uses the value up, usually to turn it into something else, as `into_bytes()` does.
- no `self`: an *associated function*, called with `::`. Mostly constructors, such as
  `String::new()`.

A plain function is fine if the work doesn't clearly belong to one type.

### In C

You imitate it with names and a pointer: `void stack_push(struct Stack *s, int value)`. That's in
fact what a Rust method is. `s.push(5)` is short for `Stack::push(&mut s, 5)`, and costs just as
much.

### Why Rust does it this way

- **No classes.** Data (`struct`) and behaviour (`impl`) are separate. So you can give *enums*
  methods too, and add methods to a type for a new trait later.
- **`new` isn't special.** It's an ordinary function that returns a finished value. In Python and
  C++, a constructor works on a half-built object, and can be interrupted there. In Rust, half-built
  objects don't exist.
- **`self` uses it up**: `file.finish()` can end the file's life, and using it afterwards doesn't
  compile. In C, a closed `FILE *` stays around, ready to be used by mistake.
