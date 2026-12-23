// TODO: finish the methods.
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
