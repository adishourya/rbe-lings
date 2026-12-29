#![deny(missing_docs)]
//! Greets people, politely or loudly. (This `//!` line documents the whole crate.)

/// A human being is represented here.
pub struct Person {
    name: String,
    /// How the person likes to be greeted.
    pub style: Greeting,
}

impl Person {
    /// Creates a person with the given name, who likes a normal greeting.
    pub fn new(name: &str) -> Person {
        Person {
            name: name.to_string(),
            style: Greeting::Normal,
        }
    }

    /// Gives a friendly hello!
    pub fn hello(&self) -> String {
        match self.style {
            Greeting::Normal => format!("Hello, {}!", self.name),
            Greeting::Loud => format!("HELLO, {}!", self.name.to_uppercase()),
        }
    }
}

/// How loud a greeting is.
pub enum Greeting {
    #[doc = "Says it. (`#[doc = \"...\"]` is what a `///` comment turns into.)"]
    Normal,
    /// Shouts it.
    Loud,
}

// Hidden items don't show up in `cargo doc`, so `missing_docs` doesn't ask for docs on them.
#[doc(hidden)]
pub fn __greeting_count() -> u32 {
    2
}

fn main() {
    let mut person = Person::new("Ferris");
    println!("{}", person.hello());
    person.style = Greeting::Loud;
    println!(
        "{} ({} greeting styles)",
        person.hello(),
        __greeting_count()
    );
}
