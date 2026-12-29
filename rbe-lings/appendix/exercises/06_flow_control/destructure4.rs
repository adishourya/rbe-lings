// Practises: patterns and references: `&` in a pattern to dereference, `ref` / `ref mut` to
// borrow instead of move.
// RBE: match → Destructuring → pointers/ref

// Works because `(i32, i32)` is `Copy`: `&(a, b)` dereferences each element and copies a and b.
fn dot(pairs: &[(i32, i32)]) -> i32 {
    let mut total = 0;
    for &(a, b) in pairs {
        total += a * b;
    }
    total
}

// The name of the first adult (age >= 18), if any.
fn first_adult(people: &[(String, u32)]) -> Option<String> {
    // TODO: this doesn't compile: `&(name, age)` tries to move the `String` out of a borrowed
    // slice. Match the element without the `&` (`name` and `age` then become references),
    // and return a clone of the name.
    for &(name, age) in people {
        if age >= 18 {
            return Some(name);
        }
    }
    None
}

// Adds one to the counter and appends "!" to the label, in place.
fn bump(entry: &mut (u32, String)) {
    // TODO: destructure `*entry` with `ref mut` bindings, e.g.
    // `let (ref mut count, ref mut label) = *entry;`, then change both through them.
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
        // The slice still owns its names: nothing was moved out.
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
