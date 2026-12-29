// GOAL
//   Practise `Cell<T>` for mutation behind `&self`: `get`/`set` for `Copy` values, `replace` and
//   `take` for the rest. A `Cell` never hands out a reference to its contents.
//
//   A `Sensor` is shared by reference (`&Sensor`) between several readers, but it has to count how
//   often it was read and remember the last reading.
//
// DO
//   1. `read` doesn't compile: "cannot assign to `self.reads`, which is behind a `&` reference".
//      Change the types of the fields `reads` and `last` to `Cell`s (keep `read(&self)`!) and
//      update `new`, `read` and `reads`.
//   2. Fill in `take_last`: it returns the last reading and leaves `None` behind.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   ui: temp = 21
//   logger: temp = 22
//   2 reads, last Some(22)
//
// `rbe` also runs the tests at the bottom of this file.

use std::cell::Cell;

struct Sensor {
    name: String,
    reads: u32,
    last: Option<i32>,
}

impl Sensor {
    fn new(name: &str) -> Self {
        Sensor {
            name: name.to_string(),
            reads: 0,
            last: None,
        }
    }

    // A fake measurement: depends on how many reads came before.
    fn read(&self) -> i32 {
        self.reads += 1;
        let value = 20 + self.reads as i32;
        self.last = Some(value);
        value
    }

    fn reads(&self) -> u32 {
        self.reads
    }

    fn take_last(&self) -> Option<i32> {
        todo!()
    }
}

// Several readers holding the same `&Sensor`.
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
