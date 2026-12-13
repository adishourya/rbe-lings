use std::sync::Arc;
use std::thread;

struct Job {
    // `Arc<str>` is `Send` because its count is atomic; `Rc<str>` isn't, so any struct holding
    // one isn't either (auto traits are inferred from the fields). A plain `String` would work
    // too; `Arc` keeps the cheap clone that `Rc` gave us.
    name: Arc<str>,
    data: Vec<i32>,
}

fn job(name: &str, data: &[i32]) -> Job {
    Job {
        name: Arc::from(name),
        data: data.to_vec(),
    }
}

fn run_jobs(jobs: Vec<Job>) -> Vec<(String, i32)> {
    let handles: Vec<_> = jobs
        .into_iter()
        .map(|j| thread::spawn(move || (j.name.to_string(), j.data.iter().sum())))
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

struct Pixels {
    ptr: *mut u32,
    len: usize,
}

// SAFETY: `Pixels` is the only owner of its allocation (it came from a `Box<[u32]>` and no other
// pointer to it escapes), and all access goes through `&mut self`. Moving a `Pixels` to another
// thread therefore moves sole access along with it, exactly like moving a `Box<[u32]>`.
// We do NOT claim `Sync`: we don't need it, and claiming less is always the safer default.
unsafe impl Send for Pixels {}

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
