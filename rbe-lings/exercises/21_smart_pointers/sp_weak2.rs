// GOAL
//   Practise spotting a reference cycle, proving it leaks (a `Drop` impl that never runs), and
//   breaking it with `Weak`.
//
//   A `Person` owns their pets; each `Pet` remembers its owner. Every value counts its own drop in
//   a shared counter. The tests show that nothing is ever dropped: owner -> pet -> owner is a
//   cycle.
//
// DO
//   1. Break the cycle. Decide which direction owns, and make the other one a `Weak`. Update
//      `adopt` and `owner_name` to match.
//   2. Predict the counts in the test `counts_while_alive` (replace the 0s).
//
// RULES
//   - Leave `main` as it is. In the tests, change only what the steps say.
//
// PRINTS, when it's right
//   Rex belongs to Some("Alice")
//   dropped: 2
//
// `rbe` also runs the tests at the bottom of this file.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

struct Person {
    name: String,
    pets: RefCell<Vec<Rc<Pet>>>,
    drops: Rc<Cell<u32>>,
}

struct Pet {
    name: String,
    owner: RefCell<Option<Rc<Person>>>,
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
        owner: RefCell::new(Some(Rc::clone(owner))),
        drops: Rc::clone(&owner.drops),
    });
    owner.pets.borrow_mut().push(Rc::clone(&pet));
    pet
}

// The owner's name, or `None` if the pet has no (living) owner.
fn owner_name(pet: &Pet) -> Option<String> {
    pet.owner.borrow().as_ref().map(|p| p.name.clone())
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
        assert_eq!(counts, [0, 0, 0, 0]);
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
