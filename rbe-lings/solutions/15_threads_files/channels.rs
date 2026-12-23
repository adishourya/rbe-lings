use std::sync::mpsc;
use std::thread;

fn search(files: Vec<(String, String)>, word: &str) -> Vec<(String, usize)> {
    let (sender, receiver) = mpsc::channel();
    for (name, text) in files {
        let sender = sender.clone();
        let word = word.to_string();
        thread::spawn(move || {
            for (i, line) in text.lines().enumerate() {
                if line.contains(&word) {
                    sender.send((name.clone(), i + 1)).unwrap();
                }
            }
        });
    }
    drop(sender);
    let mut found: Vec<_> = receiver.into_iter().collect();
    found.sort();
    found
}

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
