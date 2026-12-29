// GOAL
//   Practise reading "cannot be sent between threads safely" errors, fixing them by choosing a
//   `Send` type (`Arc` for `Rc`), and opting a raw-pointer type into `Send` with an `unsafe impl`.
//
// DO
//   1. `run_jobs` doesn't compile: "`Rc<str>` cannot be sent between threads safely". Make `Job`
//      `Send` by changing the type of its `name` field (and `job`).
//   2. `fill_in_thread` doesn't compile: "`*mut u32` cannot be sent between threads safely".
//      `Pixels` owns its buffer exclusively, like a `Box<[u32]>` does. Tell the compiler, with an
//      `unsafe impl` and a `// SAFETY:` comment saying why it's sound.
//
// RULES
//   - Leave `main` and the tests as they are.
//   - Write a `// SAFETY:` comment at each `unsafe` block of yours that says why it's right.
//     (`rbe` doesn't check this one.)
//
// PRINTS, when it's right
//   [("a", 3), ("b", 10)]
//   [255, 255, 255, 255]
//
// `rbe` also runs the tests at the bottom of this file.

use std::rc::Rc;
use std::thread;

struct Job {
    name: Rc<str>,
    data: Vec<i32>,
}

fn job(name: &str, data: &[i32]) -> Job {
    Job {
        name: Rc::from(name),
        data: data.to_vec(),
    }
}

// Runs each job on its own thread; returns (name, sum of data) in job order.
fn run_jobs(jobs: Vec<Job>) -> Vec<(String, i32)> {
    let handles: Vec<_> = jobs
        .into_iter()
        .map(|j| thread::spawn(move || (j.name.to_string(), j.data.iter().sum())))
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

// A buffer of pixels behind a raw pointer (the way a C library might hand one out).
struct Pixels {
    ptr: *mut u32,
    len: usize,
}

impl Pixels {
    fn new(len: usize) -> Self {
        let boxed: Box<[u32]> = vec![0; len].into_boxed_slice();
        Pixels {
            len,
            ptr: Box::into_raw(boxed).cast::<u32>(),
        }
    }

    fn as_mut_slice(&mut self) -> &mut [u32] {
        // SAFETY: `ptr`/`len` come from a `Box<[u32]>` that we own, and `&mut self` means no
        // one else is looking at it.
        unsafe { std::slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}

impl Drop for Pixels {
    fn drop(&mut self) {
        // SAFETY: rebuilds the `Box<[u32]>` that `new` leaked, exactly once.
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(self.ptr, self.len)) });
    }
}

// Fills the buffer with `value` on a worker thread and hands it back.
fn fill_in_thread(mut p: Pixels, value: u32) -> Pixels {
    thread::spawn(move || {
        p.as_mut_slice().fill(value);
        p
    })
    .join()
    .unwrap()
}

fn main() {
    let results = run_jobs(vec![job("a", &[1, 2]), job("b", &[10])]);
    println!("{results:?}");
    let mut p = fill_in_thread(Pixels::new(4), 0xff);
    println!("{:?}", p.as_mut_slice());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_send<T: Send>() {}

    #[test]
    fn types_are_send() {
        assert_send::<Job>();
        assert_send::<Pixels>();
    }

    #[test]
    fn jobs() {
        let out = run_jobs(vec![
            job("x", &[1, 2, 3]),
            job("y", &[]),
            job("z", &[-5, 5, 7]),
        ]);
        assert_eq!(out, [("x".into(), 6), ("y".into(), 0), ("z".into(), 7)]);
    }

    #[test]
    fn pixels() {
        let mut p = fill_in_thread(Pixels::new(3), 7);
        assert_eq!(p.as_mut_slice(), [7, 7, 7]);
        let mut p = fill_in_thread(p, 9);
        assert_eq!(p.as_mut_slice(), [9, 9, 9]);
    }
}
