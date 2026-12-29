// GOAL
//   Get something out of what's only lent to you. None of the three functions compiles yet.
//
// DO
//   1. Repair `first_name(names)`: give back the first name, as a text of its own. This is the
//      only one where `clone` is right.
//   2. Repair `letters(names)`: give back how many letters both names have together. Looking at
//      them is enough.
//   3. Repair `empty(log)`: give back the old text, and leave an empty text in `log`.
//      (`std::mem::take` does both.)
//
// RULES
//   - Use `clone` only in `first_name`.
//   - Leave `main` and the first lines of the functions as they are.
//
// PRINTS, when it's right
//   Ann 7
//   [tea, cake] []
//
// `rbe` also calls your functions with other values than `main` does.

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
