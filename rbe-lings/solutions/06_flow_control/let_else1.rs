fn parse_setting(line: &str) -> Result<(String, u32), String> {
    let Some((key, value)) = line.split_once('=') else {
        return Err(format!("missing '=' in {line:?}"));
    };
    let Ok(number) = value.trim().parse() else {
        return Err(format!("{value:?} is not a number"));
    };
    // Both bindings are in scope for the rest of the function, with no nesting.
    Ok((key.to_string(), number))
}

fn sum_valid(lines: &[&str]) -> u32 {
    let mut total = 0;
    for line in lines {
        // `n` must exist after this statement, so the `else` has to leave: `continue` does.
        let Ok(n) = line.parse::<u32>() else {
            println!("skipping {line:?}");
            continue;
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
