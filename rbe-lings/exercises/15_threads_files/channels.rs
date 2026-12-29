// GOAL
//   Search several files at the same time. Each thread sends what it finds through a channel.
//
// DO
//   1. Write `search(files, word)`. It takes a `Vec<(String, String)>`, with the name and the text
//      of each file, and a `&str`.
//   2. Start one thread for each file. For each line that contains the word, it sends a tuple: the
//      name of the file and the number of the line, counted from 1.
//   3. Collect everything that arrives, and give it back as a sorted `Vec<(String, usize)>`.
//
// RULES
//   - Use `mpsc` and spawned threads. The program must come to an end: the receiver waits as long
//     as any sender still exists.
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   [("a.txt", 1), ("a.txt", 3), ("b.txt", 2)]
//
// `rbe` also runs the tests at the bottom of this file.

use std::sync::mpsc;
use std::thread;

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
