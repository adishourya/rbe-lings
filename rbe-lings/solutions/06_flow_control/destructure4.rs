fn dot(pairs: &[(i32, i32)]) -> i32 {
    let mut total = 0;
    for &(a, b) in pairs {
        total += a * b;
    }
    total
}

fn first_adult(people: &[(String, u32)]) -> Option<String> {
    // Matching a `&(String, u32)` against `(name, age)` binds both by reference
    // (`&String`, `&u32`), so nothing is moved out of the slice.
    for (name, age) in people {
        if *age >= 18 {
            return Some(name.clone());
        }
    }
    None
}

fn bump(entry: &mut (u32, String)) {
    // `ref mut` borrows each field mutably instead of trying to move it out of `*entry`.
    let (ref mut count, ref mut label) = *entry;
    *count += 1;
    label.push('!');
}

fn main() {
    let mut entry = (0, "hi".to_string());
    bump(&mut entry);
    let people = [("Ann".to_string(), 30)];
    println!(
        "{} {:?} {:?}",
        dot(&[(1, 2), (3, 4)]),
        first_adult(&people),
        entry
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dots() {
        assert_eq!(dot(&[(1, 2), (3, 4)]), 14);
    }

    #[test]
    fn adults() {
        let people = vec![
            ("Tim".to_string(), 12),
            ("Ann".to_string(), 30),
            ("Bo".to_string(), 45),
        ];
        assert_eq!(first_adult(&people), Some("Ann".to_string()));
        assert_eq!(first_adult(&people[..1]), None);
        assert_eq!(people[1].0, "Ann");
    }

    #[test]
    fn bumping() {
        let mut entry = (1, "go".to_string());
        bump(&mut entry);
        bump(&mut entry);
        assert_eq!(entry, (3, "go!!".to_string()));
    }
}
