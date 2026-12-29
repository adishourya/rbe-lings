#[derive(Clone, Copy)]
struct Book {
    title: &'static str,
    year: u32,
    edition: u32,
}

fn describe(book: &Book) -> String {
    format!("{} ({}, ed. {})", book.title, book.year, book.edition)
}

// `&mut Book` in the signature tells every caller that this function will change their book.
fn new_edition(book: &mut Book, year: u32) {
    book.year = year;
    book.edition += 1;
}

fn publish() -> (String, String) {
    // You can only lend out mutably what you are allowed to mutate yourself.
    let mut book = Book {
        title: "Gödel, Escher, Bach",
        year: 1979,
        edition: 1,
    };
    let original = book;
    // The `&mut` at the call site makes the mutation visible where it happens.
    new_edition(&mut book, 1999);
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
