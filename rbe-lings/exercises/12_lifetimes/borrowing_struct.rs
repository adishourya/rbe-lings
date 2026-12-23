// Reads settings like "volume = 7". Nothing should be copied.
//
// TODO:
// - `Setting` holds a key and a value, both parts of the line.
// - `parse(line)`: None if there's no "=". Spaces around both are cut off. Lines that begin with
//   "#" are comments, so None as well.
// - `find(text, key)`: goes through all lines, and gives the value for this key. The result may
//   outlive the key, but not the text.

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
