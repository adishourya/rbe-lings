// Practises: explicit `as` casts: integer truncation, signed/unsigned reinterpretation, and
// saturating float-to-int casts.
// RBE: Types → Casting
//
// Part 1: predict what each cast in `casts` produces, without running the code first.
// Part 2: fill in `percent`.

fn casts() -> (u8, u8, i8, u8, u8) {
    let thousand: i32 = 1000;
    let minus_one: i8 = -1;
    let two_hundred: i32 = 200;
    let big: f32 = 300.0;
    let almost_three: f32 = 2.9;
    (
        thousand as u8,
        minus_one as u8,
        two_hundred as i8,
        big as u8,
        almost_three as u8,
    )
}

// `part` as a percentage of `whole`, rounded down. Results above 255 should come out as 255.
fn percent(part: u32, whole: u32) -> u8 {
    // TODO: Rust won't divide a u32 by a u32 into a fraction. Cast both to f64, compute
    // part / whole * 100.0, and cast the result to u8. Which cast rule gives you the 255 for free?
    todo!()
}

fn main() {
    println!("{:?}", casts());
    println!("1 of 3 is {}%", percent(1, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn predict_casts() {
        // TODO: replace each 1 with the value you expect.
        let (a, b, c, d, e) = casts();
        assert_eq!(a, 1); // 1000 as u8
        assert_eq!(b, 1); // -1i8 as u8
        assert_eq!(c, 1); // 200 as i8
        assert_eq!(d, 1); // 300.0 as u8
        assert_eq!(e, 1); // 2.9 as u8
    }

    #[test]
    fn percentages() {
        assert_eq!(percent(1, 3), 33);
        assert_eq!(percent(1, 1), 100);
        assert_eq!(percent(5, 4), 125);
        assert_eq!(percent(1000, 1), 255);
    }
}
