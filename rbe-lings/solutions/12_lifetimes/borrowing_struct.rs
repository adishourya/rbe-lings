struct Setting<'a> {
    key: &'a str,
    value: &'a str,
}

fn parse(line: &str) -> Option<Setting<'_>> {
    if line.trim().starts_with('#') {
        return None;
    }
    let (key, value) = line.split_once('=')?;
    Some(Setting {
        key: key.trim(),
        value: value.trim(),
    })
}

fn find<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    for line in text.lines() {
        if let Some(setting) = parse(line) {
            if setting.key == key {
                return Some(setting.value);
            }
        }
    }
    None
}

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
