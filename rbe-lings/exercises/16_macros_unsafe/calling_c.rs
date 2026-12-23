use std::ffi::{CStr, CString, c_char, c_int};

// TODO: safe functions around three from the C library:
//
//     int atoi(const char *text);
//     char *strchr(const char *text, int letter);    // the first place with this letter, or null
//     int toupper(int letter);
//
// - `number(text)`: with atoi. None if the text has a zero byte in it (`CString::new` tells you).
// - `from_letter(text, letter)`: the rest of the text, from the first such letter on. None if it
//   isn't there. The letter is an ASCII one, given as a `u8`, like b'p'.
// - `upper(letter)`: a u8 in, a u8 out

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
