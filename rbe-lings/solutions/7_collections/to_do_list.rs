#[derive(Debug)]
struct Todo {
    items: Vec<String>,
}

impl Todo {
    fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Adds it at the end, unless it's already there.
    fn add(&mut self, item: &str) {
        let item = String::from(item);
        if !self.items.contains(&item) {
            self.items.push(item);
        }
    }

    /// Puts it first.
    fn urgent(&mut self, item: &str) {
        self.items.insert(0, String::from(item));
    }

    /// Takes out the first one, if there is one.
    fn next(&mut self) -> Option<String> {
        if self.items.is_empty() {
            return None;
        }
        Some(self.items.remove(0))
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
