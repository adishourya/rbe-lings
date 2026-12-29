// GOAL
//   Take texts apart.
//
// DO
//   1. Write `initials(name)`: it takes a `&str` and gives back a String with the first letter of
//      each word. "Ada Lovelace" gives "AL". There may be several spaces between the words, and
//      around them.
//   2. Write `count_vowels(text)`: it takes a `&str` and gives back how many of its letters are a,
//      e, i, o or u. Capitals count too.
//   3. Write `parse_line(line)`: it takes a `&str` and gives back an `Option<(&str, &str)>`. It
//      splits the line at ": ", and removes the spaces around both halves. "Tea:  green " gives
//      Some(("Tea", "green")). Without ": " it's None.
//
// RULES
//   - Leave `main` as it is.
//
// PRINTS, when it's right
//   AL
//   4
//   Some(("Tea", "green")) None
//
// `rbe` also calls your functions with other values than `main` does.

fn main() {
    println!("{}", initials("Ada Lovelace"));
    println!("{}", count_vowels("Apple pie"));
    println!("{:?} {:?}", parse_line("Tea:  green "), parse_line("Tea"));
}
