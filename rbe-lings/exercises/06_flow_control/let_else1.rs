// Practises: `let`-`else`: bind on success, and leave the function (or loop) otherwise.
// The `else` block must diverge: `return`, `break`, `continue` or `panic!`.
// RBE: Flow of Control → let-else

// Parses "key=value" where value is a number, e.g. "width=80".
fn parse_setting(line: &str) -> Result<(String, u32), String> {
    let Some((key, value)) = line.split_once('=') else {
        return Err(format!("missing '=' in {line:?}"));
    };
    // TODO: parse `value` (trimmed) into a u32 with another `let`-`else`, binding `Ok(number)`.
    // On failure return Err(format!("{value:?} is not a number")).
    todo!()
}

// Sums the numbers in `lines`, skipping lines that don't parse.
fn sum_valid(lines: &[&str]) -> u32 {
    let mut total = 0;
    for line in lines {
        // TODO: this doesn't compile: the `else` block doesn't diverge. It should skip to the
        // next line instead of carrying on.
        let Ok(n) = line.parse::<u32>() else {
            println!("skipping {line:?}");
        };
        total += n;
    }
    total
}

fn main() {
    println!(
        "{:?} {}",
        parse_setting("width=80"),
        sum_valid(&["1", "x", "2"])
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings() {
        assert_eq!(parse_setting("width=80"), Ok(("width".to_string(), 80)));
        assert_eq!(parse_setting("depth= 7 "), Ok(("depth".to_string(), 7)));
        assert_eq!(
            parse_setting("width"),
            Err("missing '=' in \"width\"".to_string())
        );
        assert_eq!(
            parse_setting("width=wide"),
            Err("\"wide\" is not a number".to_string())
        );
    }

    #[test]
    fn sums() {
        assert_eq!(sum_valid(&["1", "two", "3", ""]), 4);
    }
}
