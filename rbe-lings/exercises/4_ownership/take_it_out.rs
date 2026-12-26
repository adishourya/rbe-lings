// All three want to take something out that's only lent to them.
// TODO: repair them. `clone` is right for only one of them:
// - `first_name` has to give back a text of its own.
// - `letters` only wants to know how long both names are together.
// - `empty` gives back the old log, and leaves an empty one behind. Don't copy the letters.

fn first_name(names: &(String, String)) -> String {
    names.0
}

fn letters(names: &(String, String)) -> usize {
    let first = names.0;
    let second = names.1;
    first.len() + second.len()
}

fn empty(log: &mut String) -> String {
    *log
}

fn main() {
    let names = (String::from("Ann"), String::from("Emma"));
    println!("{} {}", first_name(&names), letters(&names));

    let mut log = String::from("tea, cake");
    let old = empty(&mut log);
    println!("[{old}] [{log}]");
}
