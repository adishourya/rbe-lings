// Doors that close by themselves.
//
// TODO:
// - `Door::open(name)` prints "open NAME". When the door ends, "close NAME" is printed.
// - `visit(hurry)`: opens "front". Then, if not in a hurry, it opens "kitchen" and prints "tea". At the end,
//   all doors must be closed, the last one opened first.
// - `one_by_one()`: opens "a", and closes it before "b" is opened.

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
