use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

struct Person {
    name: String,
    pets: RefCell<Vec<Rc<Pet>>>,
    drops: Rc<Cell<u32>>,
}

struct Pet {
    name: String,
    // The owner owns the pets, so the back-edge is the weak one. An empty `Weak::new()` would
    // serve as "no owner", so the `Option` isn't strictly needed; keeping it shows the shape.
    owner: RefCell<Option<Weak<Person>>>,
    drops: Rc<Cell<u32>>,
}

impl Drop for Person {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

impl Drop for Pet {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

fn person(name: &str, drops: &Rc<Cell<u32>>) -> Rc<Person> {
    Rc::new(Person {
        name: name.into(),
        pets: RefCell::new(vec![]),
        drops: Rc::clone(drops),
    })
}

fn adopt(owner: &Rc<Person>, pet_name: &str) -> Rc<Pet> {
    let pet = Rc::new(Pet {
        name: pet_name.into(),
        owner: RefCell::new(Some(Rc::downgrade(owner))),
        drops: Rc::clone(&owner.drops),
    });
    owner.pets.borrow_mut().push(Rc::clone(&pet));
    pet
}

fn owner_name(pet: &Pet) -> Option<String> {
    // `upgrade` fails once the owner has been dropped, so a dangling back-edge reads as `None`.
    pet.owner
        .borrow()
        .as_ref()
        .and_then(Weak::upgrade)
        .map(|p| p.name.clone())
}

fn main() {
    let drops = Rc::new(Cell::new(0));
    {
        let alice = person("Alice", &drops);
        let rex = adopt(&alice, "Rex");
        println!("{} belongs to {:?}", rex.name, owner_name(&rex));
    }
    println!("dropped: {}", drops.get());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owner_is_found() {
        let drops = Rc::new(Cell::new(0));
        let bob = person("Bob", &drops);
        let tom = adopt(&bob, "Tom");
        assert_eq!(owner_name(&tom).as_deref(), Some("Bob"));
        assert_eq!(bob.pets.borrow()[0].name, "Tom");
    }

    #[test]
    fn counts_while_alive() {
        let drops = Rc::new(Cell::new(0));
        let bob = person("Bob", &drops);
        let tom = adopt(&bob, "Tom");
        let _kit = adopt(&bob, "Kit");
        let counts = [
            Rc::strong_count(&bob),
            Rc::weak_count(&bob),
            Rc::strong_count(&tom),
            Rc::weak_count(&tom),
        ];
        // bob: only the local is strong, each pet holds a `Weak`. tom: the local + bob's list.
        assert_eq!(counts, [1, 2, 2, 0]);
    }

    #[test]
    fn everything_is_dropped() {
        let drops = Rc::new(Cell::new(0));
        {
            let bob = person("Bob", &drops);
            adopt(&bob, "Tom");
            adopt(&bob, "Kit");
        }
        assert_eq!(drops.get(), 3, "a Person or Pet leaked");
    }

    #[test]
    fn pet_outlives_owner() {
        let drops = Rc::new(Cell::new(0));
        let bob = person("Bob", &drops);
        let tom = adopt(&bob, "Tom");
        drop(bob);
        // Bob is gone (the pet doesn't keep him alive), Tom is still here.
        assert_eq!(drops.get(), 1);
        assert_eq!(owner_name(&tom), None);
    }
}
