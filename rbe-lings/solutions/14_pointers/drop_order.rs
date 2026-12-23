struct Door {
    name: String,
}

impl Door {
    fn open(name: &str) -> Self {
        println!("open {name}");
        Door {
            name: String::from(name),
        }
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        println!("close {}", self.name);
    }
}

fn visit(hurry: bool) {
    let _front = Door::open("front");
    if hurry {
        return;
    }
    let _kitchen = Door::open("kitchen");
    println!("tea");
}

fn one_by_one() {
    let a = Door::open("a");
    drop(a);
    let _b = Door::open("b");
}

fn main() {
    visit(true);
    println!("-");
    visit(false);
    println!("-");
    one_by_one();
}
