// Practises: what needs `unsafe`: dereferencing a raw pointer, calling an `unsafe fn` like
// `slice::from_raw_parts`, and reading a `union` field. Creating a raw pointer is safe; using
// it is not.
// RBE: Unsafe Operations
//
// TODO: nothing here compiles (error E0133). Wrap the smallest possible part of each function
// in an `unsafe { ... }` block, and write a `// SAFETY:` comment above it saying why it is OK.

use std::slice;

union FloatBits {
    float: f32,
    integer: u32,
}

fn read_through_pointer() -> u32 {
    let x: u32 = 10;
    let raw_p: *const u32 = &x; // safe: just an address
    *raw_p
}

fn add_one_through_pointer(x: &mut i32) {
    let p: *mut i32 = x;
    *p += 1;
}

fn sum_from_raw_parts(v: &[u32]) -> u32 {
    let pointer = v.as_ptr();
    let length = v.len();
    let rebuilt: &[u32] = slice::from_raw_parts(pointer, length);
    rebuilt.iter().sum()
}

fn bits_of(f: f32) -> u32 {
    let u = FloatBits { float: f }; // creating a union is safe
    u.integer
}

fn float_from_bits(bits: u32) -> f32 {
    let u = FloatBits { integer: bits };
    u.float
}

fn main() {
    let mut n = 41;
    add_one_through_pointer(&mut n);
    println!("{} {} {}", read_through_pointer(), n, sum_from_raw_parts(&[1, 2, 3]));
    println!("1.0f32 is {:#010x}", bits_of(1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointers() {
        assert_eq!(read_through_pointer(), 10);
        let mut n = 41;
        add_one_through_pointer(&mut n);
        assert_eq!(n, 42);
    }

    #[test]
    fn raw_parts() {
        assert_eq!(sum_from_raw_parts(&[1, 2, 3, 4]), 10);
        assert_eq!(sum_from_raw_parts(&[]), 0);
    }

    #[test]
    fn unions() {
        assert_eq!(bits_of(1.0), 0x3f80_0000);
        assert_eq!(bits_of(-2.5), (-2.5f32).to_bits());
        assert_eq!(float_from_bits(0x3f80_0000), 1.0);
    }
}
