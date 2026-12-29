// Practises: calling C functions: declare them in an `unsafe extern "C"` block with C types
// (`c_int`, `*const c_char`), mirror C structs with `#[repr(C)]`, and wrap each call in a safe
// Rust function. Everything here is in the C library (libc), which every Rust program on Linux
// already links.
// RBE: Std misc → Foreign Function Interface
//
// TODO (1): declare `strlen` in the extern block. In C: `size_t strlen(const char *s);`
// (`size_t` is `usize`; `const char *` is `*const c_char`).
// TODO (2): fill in the safe wrappers.

use std::ffi::{CString, c_char, c_int};

// C's `div_t`: `typedef struct { int quot; int rem; } div_t;`
// `#[repr(C)]` makes Rust lay the fields out exactly as C does.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct DivT {
    quot: c_int,
    rem: c_int,
}

unsafe extern "C" {
    fn abs(input: c_int) -> c_int;
    // `div_t div(int numerator, int denominator);`
    fn div(numerator: c_int, denominator: c_int) -> DivT;
}

fn c_abs(x: i32) -> i32 {
    todo!()
}

// `s` as a C string (a NUL-terminated copy, made with `CString::new`), measured by C's strlen.
// Return `None` if `s` contains a NUL byte, because then it can't be a C string.
fn c_strlen(s: &str) -> Option<usize> {
    todo!()
}

// Quotient and remainder. C's `div` is undefined for a zero denominator and for
// `i32::MIN / -1` (the result overflows), so never call it then: return `None` instead.
fn c_div(numerator: i32, denominator: i32) -> Option<(i32, i32)> {
    todo!()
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
