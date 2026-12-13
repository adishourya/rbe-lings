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
        // Both checks protect the invariant, so they belong in the safe method itself: a
        // caller-side check would make the method's soundness depend on its callers.
        if !byte.is_ascii() || self.len == self.bytes.len() {
            return Err(byte);
        }
        self.bytes[self.len] = byte;
        self.len += 1;
        Ok(())
    }

    fn truncate(&mut self, len: usize) {
        // Shrinking keeps both halves of the invariant: a prefix of ASCII bytes is ASCII.
        self.len = self.len.min(len);
    }

    /// Sets the length without checking the bytes.
    ///
    /// # Safety
    ///
    /// `len` must be at most 16, and `bytes[..len]` must all be ASCII.
    unsafe fn set_len(&mut self, len: usize) {
        // Checking the cheap half in debug builds costs nothing in release and catches the
        // most common misuse; it does NOT make the function safe (the ASCII half is unchecked).
        debug_assert!(len <= self.bytes.len());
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
