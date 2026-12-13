// Practises: defining a trait, implementing it for several types, default methods, `Self`.
// RBE: Traits

trait Animal {
    fn new(name: &'static str) -> Self;
    fn name(&self) -> &'static str;
    fn noise(&self) -> &'static str;

    // A default method: every implementor gets it unless it writes its own.
    fn talk(&self) -> String {
        format!("{} says {}", self.name(), self.noise())
    }
}

struct Sheep {
    naked: bool,
    name: &'static str,
}

impl Sheep {
    fn shear(&mut self) {
        self.naked = true;
    }
}

impl Animal for Sheep {
    fn new(name: &'static str) -> Sheep {
        Sheep { name, naked: false }
    }

    fn name(&self) -> &'static str {
        self.name
    }

    fn noise(&self) -> &'static str {
        // TODO: a sheep says "baaaaah!", but a shorn (naked) sheep says "baaaaah?".
        todo!()
    }
}

struct Dog {
    name: &'static str,
}

// TODO: implement `Animal` for `Dog`. Its noise is "woof", and it overrides `talk` so that
// it returns "<name> wags its tail" instead of using the default.

fn main() {
    // The annotation tells Rust which `Animal::new` to call.
    let mut dolly: Sheep = Animal::new("Dolly");
    println!("{}", dolly.talk());
    dolly.shear();
    println!("{}", dolly.talk());
    let rex: Dog = Animal::new("Rex");
    println!("{}", rex.talk());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheep_uses_default_talk() {
        let mut dolly: Sheep = Animal::new("Dolly");
        assert_eq!(dolly.talk(), "Dolly says baaaaah!");
        dolly.shear();
        assert_eq!(dolly.talk(), "Dolly says baaaaah?");
    }

    #[test]
    fn dog_overrides_talk() {
        let rex = Dog::new("Rex");
        assert_eq!(rex.noise(), "woof");
        assert_eq!(rex.talk(), "Rex wags its tail");
    }
}
