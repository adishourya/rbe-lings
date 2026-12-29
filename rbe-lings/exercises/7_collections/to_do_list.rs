// GOAL
//   Write the methods of a to-do list.
//
// DO
//   1. Finish `add(item)`: put the item at the end. If it's already in the list, change nothing.
//   2. Finish `urgent(item)`: put the item at the front.
//   3. Finish `next()`: take the first item out of the list and give it back in Some, or give back
//      None if the list is empty.
//
// RULES
//   - Leave the struct, `new`, `main` and the first lines of the methods as they are.
//
// PRINTS, when it's right
//   pay rent
//   buy tea
//   bake
//
// `rbe` also calls your functions with other values than `main` does.

#[derive(Debug)]
struct Todo {
    items: Vec<String>,
}

impl Todo {
    fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Adds it at the end, unless it's already there.
    fn add(&mut self, item: &str) {}

    /// Puts it first.
    fn urgent(&mut self, item: &str) {}

    /// Takes out the first one, if there is one.
    fn next(&mut self) -> Option<String> {
        None
    }
}

fn main() {
    let mut todo = Todo::new();
    todo.add("buy tea");
    todo.add("buy tea");
    todo.add("bake");
    todo.urgent("pay rent");
    while let Some(item) = todo.next() {
        println!("{item}");
    }
}
