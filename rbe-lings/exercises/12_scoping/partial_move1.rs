// Practises: partial moves: destructuring can move some fields out and only borrow (`ref`) others;
// the moved fields are gone, the rest stay usable. Types with `Drop` can't be partially moved.
// RBE: Scoping rules → Ownership and moves → Partial moves

#[derive(Debug)]
struct Person {
    name: String,
    age: Box<u8>,
}

fn introduce(person: Person) -> (String, u8) {
    // TODO (1): this moves *both* fields out of `person`, so `person.age` below is an error.
    // Change the pattern with one keyword so that `name` is moved but `age` is only borrowed.
    let Person { name, age } = person;
    let intro = format!("{name} is {age}");
    // `person` as a whole is unusable now (its `name` is gone), but `person.age` is still there.
    let years = *person.age;
    (intro, years)
}

struct Ticket {
    id: String,
    seat: u32,
}

impl Drop for Ticket {
    fn drop(&mut self) {
        println!("ticket {} for seat {} is no longer valid", self.id, self.seat);
    }
}

fn ticket_id(ticket: Ticket) -> String {
    // TODO (2): "cannot move out of type `Ticket`, which implements the `Drop` trait".
    // `drop` will still need the whole ticket. Borrow the field with `ref` and return a copy of
    // it (`.to_string()`).
    let Ticket { id, .. } = ticket;
    id
}

fn main() {
    let p = Person {
        name: String::from("Alice"),
        age: Box::new(20),
    };
    println!("{:?}", introduce(p));
    let t = Ticket {
        id: String::from("A-17"),
        seat: 4,
    };
    println!("{}", ticket_id(t));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn person() {
        let p = Person {
            name: String::from("Bob"),
            age: Box::new(41),
        };
        assert_eq!(introduce(p), (String::from("Bob is 41"), 41));
    }

    #[test]
    fn ticket() {
        let t = Ticket {
            id: String::from("Z-9"),
            seat: 1,
        };
        assert_eq!(ticket_id(t), "Z-9");
    }
}
