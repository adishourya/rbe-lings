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

fn percent(part: u32, whole: u32) -> u8 {
    // Float-to-int `as` casts saturate: anything above 255.0 becomes 255, and the fraction is
    // truncated (towards zero), so 33.33 becomes 33.
    (part as f64 / whole as f64 * 100.0) as u8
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
        let (a, b, c, d, e) = casts();
        // Integer casts keep the low bits: 1000 = 3 * 256 + 232.
        assert_eq!(a, 232);
        // -1 is all ones in two's complement, which as a u8 is 255.
        assert_eq!(b, 255);
        // 200 doesn't fit in an i8; its bits read as signed are 200 - 256.
        assert_eq!(c, -56);
        // Float to int saturates at the bound instead of wrapping.
        assert_eq!(d, 255);
        // ...and truncates towards zero rather than rounding.
        assert_eq!(e, 2);
    }

    #[test]
    fn percentages() {
        assert_eq!(percent(1, 3), 33);
        assert_eq!(percent(1, 1), 100);
        assert_eq!(percent(5, 4), 125);
        assert_eq!(percent(1000, 1), 255);
    }
}
