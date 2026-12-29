use std::collections::HashMap;

type PhoneBook = HashMap<&'static str, &'static str>;

fn phone_book() -> PhoneBook {
    let mut contacts = HashMap::new();
    contacts.insert("Daniel", "798-1364");
    contacts.insert("Ashley", "645-7689");
    contacts.insert("Katie", "435-8291");
    contacts
}

fn call(book: &PhoneBook, name: &str) -> String {
    // `get` borrows the key and returns `Option<&V>`: a missing key is not an error.
    match book.get(name) {
        Some(number) => format!("Calling {name} at {number}"),
        None => format!("Don't have {name}'s number."),
    }
}

fn change_number(
    book: &mut PhoneBook,
    name: &'static str,
    number: &'static str,
) -> Option<&'static str> {
    book.insert(name, number)
}

fn word_counts(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        // `entry` looks the key up once and gives a slot we can fill or update.
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let mut book = phone_book();
    println!("{}", call(&book, "Daniel"));
    change_number(&mut book, "Daniel", "164-6743");
    book.remove("Ashley");
    let mut names: Vec<_> = book.keys().collect();
    names.sort();
    println!("{:?}", names);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calling() {
        let mut book = phone_book();
        assert_eq!(call(&book, "Daniel"), "Calling Daniel at 798-1364");
        assert_eq!(call(&book, "Robert"), "Don't have Robert's number.");
        assert_eq!(
            change_number(&mut book, "Daniel", "164-6743"),
            Some("798-1364")
        );
        assert_eq!(change_number(&mut book, "Robert", "956-1745"), None);
        assert_eq!(call(&book, "Daniel"), "Calling Daniel at 164-6743");
        assert_eq!(book.len(), 4);
    }

    #[test]
    fn counting() {
        let counts = word_counts("the cat and the hat and the bat");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["and"], 2);
        assert_eq!(counts.get("cat"), Some(&1));
        assert_eq!(counts.get("dog"), None);
        assert_eq!(counts.len(), 5);
    }
}
