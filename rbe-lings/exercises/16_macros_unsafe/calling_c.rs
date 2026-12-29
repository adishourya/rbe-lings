// GOAL
//   Call three functions from the C library, and make them safe to use.
//
// DO
//   1. In the `extern` block, declare `atoi` and `strchr` as well. This is how they look in C:
//        int atoi(const char *text);                  // the number at the start of the text
//        char *strchr(const char *text, int letter);  // the first place with this letter, or null
//   2. Write `number(text)`: it takes a `&str` and gives back an `Option<i32>` with what `atoi`
//      says. If the text has a zero byte in it, that's None. (`CString::new` tells you.)
//   3. Write `from_letter(text, letter)`: it takes a `&str` and an ASCII letter as a `u8`, like
//      b'p'. It gives back an `Option<String>` with the rest of the text from the first such
//      letter on, or None if the letter isn't there. Use `strchr`.
//   4. Write `upper(letter)`: it takes a `u8` and gives back a `u8`. Use `toupper`, which is
//      already declared.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   Some(42) None
//   Some("pot") None
//   A
//
// `rbe` also runs the tests at the bottom of this file.

use std::ffi::{CStr, CString, c_char, c_int};

unsafe extern "C" {
    safe fn toupper(letter: c_int) -> c_int;
    // TODO: the other two
}

fn main() {
    println!("{:?} {:?}", number("42 cups"), number("4\02"));
    println!(
        "{:?} {:?}",
        from_letter("teapot", b'p'),
        from_letter("teapot", b'x')
    );
    println!("{}", upper(b'a') as char);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(
            (number("42 cups"), number("tea"), number("4\02")),
            (Some(42), Some(0), None)
        );
        assert_eq!(from_letter("teapot", b'p'), Some(String::from("pot")));
        assert_eq!(from_letter("teapot", b'x'), None);
        assert_eq!((upper(b'a'), upper(b'7')), (b'A', b'7'));
    }
}
