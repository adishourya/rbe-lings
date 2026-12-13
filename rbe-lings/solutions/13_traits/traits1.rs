// Practises: defining a trait, implementing it for several types, default methods, `Self`.
// RBE: Traits

trait Animal {
    // `Self` is whatever type implements the trait, so `new` builds a `Sheep` or a `Dog`.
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
        // Methods can depend on the state of `self`; the default `talk` picks this up.
        if self.naked { "baaaaah?" } else { "baaaaah!" }
    }
}

struct Dog {
    name: &'static str,
}

impl Animal for Dog {
    fn new(name: &'static str) -> Dog {
        Dog { name }
    }

    fn name(&self) -> &'static str {
        self.name
    }

    fn noise(&self) -> &'static str {
        "woof"
    }

    // Overriding the default: a dog's `talk` is different from everyone else's.
    fn talk(&self) -> String {
        format!("{} wags its tail", self.name)
    }
}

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
