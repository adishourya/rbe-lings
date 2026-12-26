fn first_name(names: &(String, String)) -> String {
    names.0.clone()
}

fn letters(names: &(String, String)) -> usize {
    let first = &names.0;
    let second = &names.1;
    first.len() + second.len()
}

fn empty(log: &mut String) -> String {
    std::mem::take(log)
}

fn main() {
    let names = (String::from("Ann"), String::from("Emma"));
    println!("{} {}", first_name(&names), letters(&names));

    let mut log = String::from("tea, cake");
    let old = empty(&mut log);
    println!("[{old}] [{log}]");
}
