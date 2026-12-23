// TODO:
// - `initials(name)`: "Ada Lovelace" gives "AL"
// - `count_vowels(text)`: how many of a, e, i, o, u? Capitals count too.
// - `parse_line(line)`: "Tea: green" gives Some(("Tea", "green")), and without ": " it's None.
//   Spaces around both halves should go.

fn main() {
    println!("{}", initials("Ada Lovelace"));
    println!("{}", count_vowels("Apple pie"));
    println!("{:?} {:?}", parse_line("Tea:  green "), parse_line("Tea"));
}
