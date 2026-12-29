// GOAL
//   A thousand numbers in a Box go into a function and come back. Find out what's really copied on
//   the way.
//
// DO
//   1. In `visit`, replace `todo!()`: collect the three pieces of evidence below, and give back a
//      tuple with the Box and the `Evidence`.
//   2. `box_at`: the address of the variable `numbers` itself, as a text. (`format!` with `{:p}`)
//   3. `contents_at`: the address of the thousand numbers on the heap, as a text.
//   4. `bytes`: how many bytes the Box itself takes, which is what a move copies. (`size_of_val`)
//
// RULES
//   - Leave the struct, the first line of `visit`, `main` and the tests as they are.
//
// PRINTS, when it's right
//   A move copies 8 bytes
//   The Box is a new variable: true
//   The contents stayed: true
//   350
//
// `rbe` also runs the tests at the bottom of this file.

struct Evidence {
    box_at: String,
    contents_at: String,
    bytes: usize,
}

fn visit(numbers: Box<[i32; 1000]>) -> (Box<[i32; 1000]>, Evidence) {
    todo!()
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
