// Practises: early returns: `match` on each step and `return Err(...)` as soon as one fails.
// RBE: Error handling → Result → Early returns

// Parses "x,y" into a point. The errors are `String`s here, so we can say exactly what was wrong.
fn parse_point(s: &str) -> Result<(i32, i32), String> {
    let (x, y) = match s.split_once(',') {
        Some(parts) => parts,
        None => return Err(format!("expected `x,y`, got `{s}`")),
    };
    // TODO: parse the trimmed `x` and `y` as `i32`s, the same way: `match`, and on an error
    // `return` early with "bad x: <error>" or "bad y: <error>". Then return the point.
    todo!()
}

fn main() {
    println!("{:?}", parse_point("3, -4"));
    println!("{:?}", parse_point("3 -4"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok() {
        assert_eq!(parse_point("3,4"), Ok((3, 4)));
        assert_eq!(parse_point(" 3 , -4 "), Ok((3, -4)));
    }

    #[test]
    fn errors() {
        assert_eq!(
            parse_point("3 4"),
            Err("expected `x,y`, got `3 4`".to_string())
        );
        assert_eq!(
            parse_point("a,4"),
            Err("bad x: invalid digit found in string".to_string())
        );
        assert_eq!(
            parse_point("3,"),
            Err("bad y: cannot parse integer from empty string".to_string())
        );
    }
}
