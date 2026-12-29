use std::ffi::{CString, c_char, c_int};

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct DivT {
    quot: c_int,
    rem: c_int,
}

unsafe extern "C" {
    fn abs(input: c_int) -> c_int;
    fn div(numerator: c_int, denominator: c_int) -> DivT;
    fn strlen(s: *const c_char) -> usize;
}

fn c_abs(x: i32) -> i32 {
    // SAFETY: `abs` takes and returns plain integers; it can't touch our memory.
    unsafe { abs(x) }
}

fn c_strlen(s: &str) -> Option<usize> {
    // C finds the end of a string by its NUL byte, so a Rust string with a NUL inside it
    // would be cut short: `CString::new` refuses it.
    let c_string = CString::new(s).ok()?;
    // SAFETY: the pointer is valid and NUL-terminated for as long as `c_string` lives, which is
    // past the end of this call.
    Some(unsafe { strlen(c_string.as_ptr()) })
}

fn c_div(numerator: i32, denominator: i32) -> Option<(i32, i32)> {
    // Undefined behaviour in C is undefined behaviour in our program too, so rule it out first.
    if denominator == 0 || (numerator == i32::MIN && denominator == -1) {
        return None;
    }
    // SAFETY: both cases C leaves undefined were excluded above.
    let result = unsafe { div(numerator, denominator) };
    Some((result.quot, result.rem))
}

fn main() {
    println!("abs(-3) = {}", c_abs(-3));
    println!("strlen(\"hello\") = {:?}", c_strlen("hello"));
    println!("div(17, 5) = {:?}", c_div(17, 5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absolute() {
        assert_eq!(c_abs(-3), 3);
        assert_eq!(c_abs(7), 7);
    }

    #[test]
    fn lengths() {
        assert_eq!(c_strlen("hello"), Some(5));
        assert_eq!(c_strlen(""), Some(0));
        assert_eq!(c_strlen("café"), Some(5)); // bytes, not chars
        assert_eq!(c_strlen("nul\0inside"), None);
    }

    #[test]
    fn division() {
        assert_eq!(c_div(17, 5), Some((3, 2)));
        assert_eq!(c_div(-17, 5), Some((-3, -2)));
        assert_eq!(c_div(1, 0), None);
        assert_eq!(c_div(i32::MIN, -1), None);
    }
}
