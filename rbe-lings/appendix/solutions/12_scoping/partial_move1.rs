#[derive(Debug)]
struct Person {
    name: String,
    age: Box<u8>,
}

fn introduce(person: Person) -> (String, u8) {
    // `name` moves out; `ref age` borrows `person.age` in place, so that field is never moved.
    let Person { name, ref age } = person;
    let intro = format!("{name} is {age}");
    let years = *person.age;
    (intro, years)
}

struct Ticket {
    id: String,
    seat: u32,
}

impl Drop for Ticket {
    fn drop(&mut self) {
        println!(
            "ticket {} for seat {} is no longer valid",
            self.id, self.seat
        );
    }
}

fn ticket_id(ticket: Ticket) -> String {
    // A `Drop` type must stay whole until `drop` runs, so we may only borrow its fields and copy
    // what we need out of them.
    let Ticket { ref id, .. } = ticket;
    id.to_string()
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
