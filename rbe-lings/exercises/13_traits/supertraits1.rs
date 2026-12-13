// Practises: supertraits (a trait that requires other traits) and using them through `dyn`.
// RBE: Traits → Supertraits

trait Person {
    fn name(&self) -> String;
}

// Every `Student` must also be a `Person`.
trait Student: Person {
    fn university(&self) -> String;
}

trait Programmer {
    fn fav_language(&self) -> String;
}

// A `CompSciStudent` must be both a `Programmer` and a `Student` (and so a `Person`).
trait CompSciStudent: Programmer + Student {
    fn git_username(&self) -> String;
}

struct Alice;

impl Person for Alice {
    fn name(&self) -> String {
        "Alice".to_string()
    }
}

impl Programmer for Alice {
    fn fav_language(&self) -> String {
        "Rust".to_string()
    }
}

// TODO: this impl doesn't compile yet. Read the error: which supertrait is Alice missing?
// Implement it (Alice attends "TU Delft").
impl CompSciStudent for Alice {
    fn git_username(&self) -> String {
        "alice42".to_string()
    }
}

fn greeting(student: &dyn CompSciStudent) -> String {
    // TODO: return "My name is <name> and I attend <university>. My favorite language is
    // <language>. My Git username is <username>" (all on one line).
    todo!()
}

fn main() {
    println!("{}", greeting(&Alice));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets() {
        assert_eq!(
            greeting(&Alice),
            "My name is Alice and I attend TU Delft. My favorite language is Rust. \
             My Git username is alice42"
        );
    }
}
