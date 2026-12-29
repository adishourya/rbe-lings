// GOAL
//   Let doors close by themselves, with `Drop`.
//
// DO
//   1. Write `Door::open(name)`: it takes a `&str`, prints "open " and the name, and gives back a
//      `Door`.
//   2. Implement `Drop` for `Door`: when a door ends, it prints "close " and its name.
//   3. Write `visit(hurry)`: it opens "front". If `hurry` is false, it then opens "kitchen" and
//      prints "tea". At the end of the function all doors close, the last one opened first.
//   4. Write `one_by_one()`: it opens "a", closes it, and only then opens "b".
//
// RULES
//   - All "close" lines must come from `Drop`: don't print them yourself.
//   - Leave the struct and `main` as they are.
//
// PRINTS, when it's right
//   open front
//   close front
//   -
//   open front
//   open kitchen
//   tea
//   close kitchen
//   close front
//   -
//   open a
//   close a
//   open b
//   close b

struct Door {
    name: String,
}

fn main() {
    visit(true);
    println!("-");
    visit(false);
    println!("-");
    one_by_one();
}
