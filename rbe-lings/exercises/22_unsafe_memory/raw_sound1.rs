// GOAL
//   Practise soundness. A type's `unsafe` blocks rely on an invariant; every SAFE method must keep
//   it, whatever the caller passes. Methods that can't check must become `unsafe fn` with a
//   `# Safety` section.
//
//   `AsciiBuf` stores up to 16 ASCII bytes inline. Its invariant:
//       len <= 16, and bytes[..len] are all ASCII.
//   `as_str` relies on it in two `unsafe` blocks (no bounds check, no UTF-8 check). Those blocks
//   are fine. The bugs are in the SAFE methods, which let callers break the invariant. (The
//   `debug_assert!` in `as_str` turns a broken invariant into a panic in debug builds; in release
//   builds these bugs would be undefined behaviour.)
//
// DO
//   1. `push` is unsound: it accepts non-ASCII bytes, and panics when full. Make it return
//      `Err(byte)` in both cases instead.
//   2. `truncate` is unsound: it can grow `len`. Make it only ever shrink (like `Vec::truncate`, a
//      bigger `len` is a no-op).
//   3. `set_len` can't check that the bytes it exposes are ASCII, so it must not be safe. Make it
//      an `unsafe fn`, document its contract in a `/// # Safety` section, and add the
//      `debug_assert!` that catches the easy half of misuse.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   "hello" Err(233)
//
// `rbe` also runs the tests at the bottom of this file.

struct AsciiBuf {
    bytes: [u8; 16],
    len: usize,
}

impl AsciiBuf {
    fn new() -> Self {
        AsciiBuf {
            bytes: [0; 16],
            len: 0,
        }
    }

    fn push(&mut self, byte: u8) -> Result<(), u8> {
        // (Indexing panics when full instead of corrupting memory, but `len` is still bumped
        // for a non-ASCII byte, and that breaks the invariant.)
        self.bytes[self.len] = byte;
        self.len += 1;
        Ok(())
    }

    fn truncate(&mut self, len: usize) {
        self.len = len;
    }

    fn set_len(&mut self, len: usize) {
        self.len = len;
    }

    fn as_str(&self) -> &str {
        // Cheap insurance: in debug builds a broken invariant panics here instead of being UB.
        debug_assert!(self.len <= 16 && self.bytes[..self.len].is_ascii());
        // SAFETY: invariant: `len <= 16`, so the range is in bounds.
        let bytes = unsafe { self.bytes.get_unchecked(..self.len) };
        // SAFETY: invariant: those bytes are ASCII, and ASCII is valid UTF-8.
        unsafe { std::str::from_utf8_unchecked(bytes) }
    }
}

fn main() {
    let mut b = AsciiBuf::new();
    for &c in b"hello" {
        b.push(c).unwrap();
    }
    let rejected = b.push(0xE9);
    println!("{:?} {:?}", b.as_str(), rejected);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_checks() {
        let mut b = AsciiBuf::new();
        assert_eq!(b.push(b'h'), Ok(()));
        assert_eq!(b.push(b'i'), Ok(()));
        assert_eq!(b.push(0xC3), Err(0xC3)); // the first byte of "é" in UTF-8
        assert_eq!(b.as_str(), "hi");
    }

    #[test]
    fn push_when_full() {
        let mut b = AsciiBuf::new();
        for _ in 0..16 {
            b.push(b'x').unwrap();
        }
        assert_eq!(b.push(b'y'), Err(b'y'));
        assert_eq!(b.as_str().len(), 16);
    }

    #[test]
    fn truncate_never_grows() {
        let mut b = AsciiBuf::new();
        for &c in b"abc" {
            b.push(c).unwrap();
        }
        b.truncate(100);
        assert_eq!(b.as_str(), "abc");
        b.truncate(1);
        assert_eq!(b.as_str(), "a");
    }

    #[test]
    fn set_len_is_for_callers_who_know() {
        let mut b = AsciiBuf::new();
        b.bytes[..2].copy_from_slice(b"ok");
        // SAFETY: bytes[..2] were just set to ASCII, and 2 <= 16.
        unsafe { b.set_len(2) };
        assert_eq!(b.as_str(), "ok");
    }
}
