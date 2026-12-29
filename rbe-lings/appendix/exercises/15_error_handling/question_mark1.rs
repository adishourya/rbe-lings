// Practises: `?` on `Option`: take the value out of a `Some`, or return `None` right away.
// RBE: Error handling → Option & unwrap → Unpacking options with `?`

struct Person {
    job: Option<Job>,
}

#[derive(Clone, Copy)]
struct Job {
    phone_number: Option<PhoneNumber>,
}

#[derive(Clone, Copy)]
struct PhoneNumber {
    area_code: Option<u8>,
    number: u32,
}

impl Person {
    // The long way, with nested `match`es.
    fn work_phone_area_code(&self) -> Option<u8> {
        match self.job {
            Some(job) => match job.phone_number {
                Some(phone) => phone.area_code,
                None => None,
            },
            None => None,
        }
    }

    fn work_phone_number(&self) -> Option<u32> {
        // TODO: the work phone's `number`, or `None` if there is no job or no phone.
        // Use `?`, and compare with how long the function above is.
        todo!()
    }
}

fn sum_first_two(v: &[i32]) -> Option<i32> {
    // TODO: the sum of the first two elements, or `None` if there are fewer than two.
    // `v.first()` and `v.get(1)` return `Option<&i32>`; use `?` on both.
    todo!()
}

fn main() {
    let p = Person {
        job: Some(Job {
            phone_number: Some(PhoneNumber {
                area_code: Some(61),
                number: 439222222,
            }),
        }),
    };
    println!("{:?}", p.work_phone_area_code());
    println!("{:?}", p.work_phone_number());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(area_code: Option<u8>, has_phone: bool, has_job: bool) -> Person {
        let phone = PhoneNumber {
            area_code,
            number: 1234,
        };
        Person {
            job: has_job.then_some(Job {
                phone_number: has_phone.then_some(phone),
            }),
        }
    }

    #[test]
    fn area_codes() {
        assert_eq!(
            person(Some(61), true, true).work_phone_area_code(),
            Some(61)
        );
        assert_eq!(person(None, true, true).work_phone_area_code(), None);
        assert_eq!(person(Some(61), false, true).work_phone_area_code(), None);
        assert_eq!(person(Some(61), true, false).work_phone_area_code(), None);
    }

    #[test]
    fn numbers() {
        assert_eq!(person(None, true, true).work_phone_number(), Some(1234));
        assert_eq!(person(None, false, true).work_phone_number(), None);
        assert_eq!(person(None, true, false).work_phone_number(), None);
    }

    #[test]
    fn first_two() {
        assert_eq!(sum_first_two(&[1, 2, 3]), Some(3));
        assert_eq!(sum_first_two(&[1]), None);
        assert_eq!(sum_first_two(&[]), None);
    }
}
