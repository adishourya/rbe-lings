// Practises: `Clone` for an explicit deep copy, `Copy` for cheap implicit copies.
// RBE: Traits → Clone

#[derive(Debug, Clone, PartialEq)]
struct Inventory {
    items: Vec<String>,
}

// A `Vec` owns heap memory, so `Inventory` can't be `Copy`. `.clone()` copies the whole `Vec`
// on purpose, so `before` and `after` are independent.
fn snapshot_and_add(inv: Inventory, item: &str) -> (Inventory, Inventory) {
    let before = inv.clone();
    let mut after = inv;
    after.items.push(item.to_string());
    (before, after)
}

// Two `i32`s: copying the bits is all it takes, so it can be `Copy`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn twice(p: Point) -> [Point; 2] {
    [p, p]
}

fn main() {
    let inv = Inventory {
        items: vec!["sword".to_string()],
    };
    let (before, after) = snapshot_and_add(inv, "shield");
    println!("{before:?} -> {after:?}");
    println!("{:?}", twice(Point { x: 1, y: 2 }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot() {
        let inv = Inventory {
            items: vec!["sword".to_string()],
        };
        let (before, after) = snapshot_and_add(inv, "shield");
        assert_eq!(before.items, ["sword"]);
        assert_eq!(after.items, ["sword", "shield"]);
    }

    #[test]
    fn copies() {
        let p = Point { x: 1, y: 2 };
        assert_eq!(twice(p), [p, p]);
    }
}
