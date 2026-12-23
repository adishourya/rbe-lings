use std::ffi::{CStr, CString, c_char, c_int};

unsafe extern "C" {
    safe fn toupper(letter: c_int) -> c_int;
    fn atoi(text: *const c_char) -> c_int;
    fn strchr(text: *const c_char, letter: c_int) -> *mut c_char;
}

fn number(text: &str) -> Option<i32> {
    let text = CString::new(text).ok()?;
    // SAFETY: `text` is a valid C text for the whole call.
    Some(unsafe { atoi(text.as_ptr()) })
}

fn from_letter(text: &str, letter: u8) -> Option<String> {
    let text = CString::new(text).ok()?;
    // SAFETY: `text` is a valid C text. The result is null or points into it, and is copied while
    // `text` is still there.
    unsafe {
        let found = strchr(text.as_ptr(), c_int::from(letter));
        if found.is_null() {
            return None;
        }
        Some(CStr::from_ptr(found).to_string_lossy().into_owned())
    }
}

fn upper(letter: u8) -> u8 {
    toupper(c_int::from(letter)) as u8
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
