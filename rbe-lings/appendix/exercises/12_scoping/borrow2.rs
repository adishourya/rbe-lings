// Practises: mutable borrows: `&mut T` lets a function change data it doesn't own, but only if the
// owner is itself mutable; `&T` is read-only.
// RBE: Scoping rules → Borrowing → Mutability
//
// TODO: `publish` doesn't compile. There are three small mistakes, and the compiler reports them
// one at a time. Fix each, reading the error first. Don't change `describe` or the tests.

#[derive(Clone, Copy)]
struct Book {
    // `&'static str` is a reference to a string in read-only memory.
    title: &'static str,
    year: u32,
    edition: u32,
}

// Only reads: an immutable borrow is enough.
fn describe(book: &Book) -> String {
    format!("{} ({}, ed. {})", book.title, book.year, book.edition)
}

// Changes the book it is given.
fn new_edition(book: &Book, year: u32) {
    book.year = year;
    book.edition += 1;
}

fn publish() -> (String, String) {
    let book = Book {
        title: "Gödel, Escher, Bach",
        year: 1979,
        edition: 1,
    };
    // `Book` is `Copy`: this is an independent copy that we keep unchanged.
    let original = book;
    new_edition(&book, 1999);
    (describe(&original), describe(&book))
}

fn main() {
    let (before, after) = publish();
    println!("{before}\n{after}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editions() {
        let (before, after) = publish();
        assert_eq!(before, "Gödel, Escher, Bach (1979, ed. 1)");
        assert_eq!(after, "Gödel, Escher, Bach (1999, ed. 2)");
    }
}
