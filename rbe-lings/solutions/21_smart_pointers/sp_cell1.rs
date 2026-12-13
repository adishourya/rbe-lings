use std::cell::Cell;

struct Sensor {
    name: String,
    // `Cell` makes these writable through `&self`. It's sound because a `Cell` never lends out
    // a `&u32` or `&Option<i32>`: there is no reference that an overwrite could invalidate.
    reads: Cell<u32>,
    last: Cell<Option<i32>>,
}

impl Sensor {
    fn new(name: &str) -> Self {
        Sensor {
            name: name.to_string(),
            reads: Cell::new(0),
            last: Cell::new(None),
        }
    }

    fn read(&self) -> i32 {
        let n = self.reads.get() + 1;
        self.reads.set(n);
        let value = 20 + n as i32;
        self.last.set(Some(value));
        value
    }

    fn reads(&self) -> u32 {
        self.reads.get()
    }

    fn take_last(&self) -> Option<i32> {
        // `take` = `replace(Default::default())`; it works for non-`Copy` types too.
        self.last.take()
    }
}

fn poll(sensor: &Sensor, readers: &[&str]) -> Vec<String> {
    readers
        .iter()
        .map(|r| format!("{r}: {} = {}", sensor.name, sensor.read()))
        .collect()
}

fn main() {
    let s = Sensor::new("temp");
    for line in poll(&s, &["ui", "logger"]) {
        println!("{line}");
    }
    println!("{} reads, last {:?}", s.reads(), s.take_last());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_through_shared_refs() {
        let s = Sensor::new("t");
        let (a, b) = (&s, &s);
        assert_eq!(a.read(), 21);
        assert_eq!(b.read(), 22);
        assert_eq!(s.reads(), 2);
        assert_eq!(poll(&s, &["x"]), ["x: t = 23"]);
    }

    #[test]
    fn take_last_empties() {
        let s = Sensor::new("t");
        assert_eq!(s.take_last(), None);
        s.read();
        s.read();
        assert_eq!(s.take_last(), Some(22));
        assert_eq!(s.take_last(), None);
        assert_eq!(s.reads(), 2);
    }

    #[test]
    fn no_overhead() {
        // A `Cell<T>` is exactly as big as a `T`.
        assert_eq!(std::mem::size_of::<Cell<u32>>(), std::mem::size_of::<u32>());
    }
}
