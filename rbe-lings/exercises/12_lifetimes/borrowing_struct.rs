// GOAL
//   Read settings like "volume = 7" without copying any text.
//
// DO
//   1. Make a struct `Setting` with the fields `key` and `value`. Both are `&str`, and parts of
//      the line.
//   2. Write `parse(line)`: it gives back an `Option` with a `Setting`. It splits the line at the
//      "=", and removes the spaces around both halves. If there's no "=", or the line begins with
//      "#", it's None.
//   3. Write `find(text, key)`: it goes through all lines and gives back the value of the first
//      setting with this key, as an `Option<&str>`, or None. The result comes from `text`, not
//      from `key`, so give the lifetimes accordingly.
//
// RULES
//   - Make no new texts: the word `String` may not be in your code.
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   Some("7") None
//
// `rbe` also runs the tests at the bottom of this file.

fn main() {
    let text = "# sound\nvolume = 7\nmuted = no";
    println!("{:?} {:?}", find(text, "volume"), find(text, "colour"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let s = parse(" volume = 7 ").unwrap();
        assert_eq!((s.key, s.value), ("volume", "7"));
        assert!(parse("volume").is_none());
        assert!(parse("# a = b").is_none());
        let text = ["muted = ", "no"].concat();
        let value = {
            let key = ["mu", "ted"].concat();
            find(&text, &key)
        };
        assert_eq!(value, Some("no"));
    }
}
