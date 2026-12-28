struct Evidence {
    box_at: String,
    contents_at: String,
    bytes: usize,
}

fn visit(numbers: Box<[i32; 1000]>) -> (Box<[i32; 1000]>, Evidence) {
    let evidence = Evidence {
        box_at: format!("{:p}", &numbers),
        contents_at: format!("{numbers:p}"),
        bytes: size_of_val(&numbers),
    };
    (numbers, evidence)
}

fn main() {
    let year = Box::new([350; 1000]);
    let (outside, contents) = (format!("{:p}", &year), format!("{year:p}"));
    let (year, inside) = visit(year);
    println!("A move copies {} bytes", inside.bytes);
    println!("The Box is a new variable: {}", outside != inside.box_at);
    println!("The contents stayed: {}", contents == inside.contents_at);
    println!("{}", year[999]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let numbers = Box::new([7; 1000]);
        let (outside, contents) = (format!("{:p}", &numbers), format!("{numbers:p}"));
        let (back, inside) = visit(numbers);
        assert_eq!(
            inside.contents_at, contents,
            "the numbers stay where they are"
        );
        assert_eq!(format!("{back:p}"), contents);
        assert!(inside.box_at.starts_with("0x"));
        assert_ne!(inside.box_at, outside, "the Box itself is a new variable");
        assert_ne!(inside.box_at, contents);
        assert_eq!(
            inside.bytes, 8,
            "only the address is copied, not 4000 bytes"
        );
    }
}
