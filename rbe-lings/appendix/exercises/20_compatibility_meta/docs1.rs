// Practises: doc comments: `///` documents the item after it, `//!` the item it is inside
// (here, the crate), `#[doc = "..."]` is what both turn into, and `#[doc(hidden)]` keeps an item
// out of the docs. `#![deny(missing_docs)]` turns undocumented public items into errors.
// RBE: Meta → Documentation
//
// This exercise has no tests: it is done when it compiles and runs. Plain `//` comments like
// these are invisible to rustdoc, so they don't count as documentation.
#![deny(missing_docs)]
// TODO (1): the crate itself has no documentation. Add a `//!` line here.

/// A human being is represented here.
pub struct Person {
    // Private fields don't need docs.
    name: String,
    /// How the person likes to be greeted.
    pub style: Greeting,
}

impl Person {
    // TODO (2): these two methods are public and undocumented. Turn these plain comments into
    // doc comments.

    // Creates a person with the given name, who likes a normal greeting.
    pub fn new(name: &str) -> Person {
        Person {
            name: name.to_string(),
            style: Greeting::Normal,
        }
    }

    // Gives a friendly hello!
    pub fn hello(&self) -> String {
        match self.style {
            Greeting::Normal => format!("Hello, {}!", self.name),
            Greeting::Loud => format!("HELLO, {}!", self.name.to_uppercase()),
        }
    }
}

// TODO (3): `//!` documents the item it is *inside*, so here it is an error. Make it document
// `Greeting`, the item that follows.
//! How loud a greeting is.
pub enum Greeting {
    #[doc = "Says it. (`#[doc = \"...\"]` is what a `///` comment turns into.)"]
    Normal,
    /// Shouts it.
    Loud,
}

// TODO (4): this is an internal helper that has to be `pub` for technical reasons. Don't
// document it: hide it from the docs with `#[doc(hidden)]` instead.
pub fn __greeting_count() -> u32 {
    2
}

fn main() {
    let mut person = Person::new("Ferris");
    println!("{}", person.hello());
    person.style = Greeting::Loud;
    println!("{} ({} greeting styles)", person.hello(), __greeting_count());
}
