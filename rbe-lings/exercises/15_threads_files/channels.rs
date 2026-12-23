use std::sync::mpsc;
use std::thread;

// Several files are searched at the same time. Each thread sends what it finds.
//
// TODO:
// - `search(files, word)`: one thread for each file (a name and its text). For each line that
//   contains the word, it sends (name, line number from 1). Gives back everything, sorted.
// - The program must not hang.

fn main() {
    let files = vec![
        (String::from("a.txt"), String::from("tea\ncake\ngreen tea")),
        (String::from("b.txt"), String::from("milk\ntea")),
    ];
    println!("{:?}", search(files, "tea"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let file = |name: &str, text: &str| (name.to_string(), text.to_string());
        let files = vec![
            file("b", "milk\ntea"),
            file("a", "tea\ncake\ngreen tea"),
            file("c", ""),
        ];
        let found = search(files, "tea");
        assert_eq!(
            found,
            vec![
                (String::from("a"), 1),
                (String::from("a"), 3),
                (String::from("b"), 2)
            ]
        );
        assert!(search(vec![], "tea").is_empty());
    }
}
