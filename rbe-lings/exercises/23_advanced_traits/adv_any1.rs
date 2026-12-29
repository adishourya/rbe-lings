// GOAL
//   Practise `dyn Any`, `TypeId` and checked downcasts (`downcast_ref`, `downcast_mut`,
//   `Box<dyn Any>::downcast`), and getting from your own trait object to `&dyn Any`.
//
//   Part 1: `TypeMap` stores at most one value of each type, keyed by its `TypeId`: the
//   "extensions" map that web frameworks and game engines use to let plugins attach state.
//
//   Part 2: plugins live behind `Box<dyn Plugin>`. A caller who knows a plugin is the `Counter`
//   wants to reach its `hits` field.
//
// DO
//   1. Write `insert`, `get`, `get_mut` and `remove`. `insert` and `remove` return the previous
//      value, if any, as a `T` (not as a `Box<dyn Any>`).
//   2. Finish `as_any` for `Counter`, and write `find_counter`.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   Some("config") Some(42)
//   ["echo", "counter"], counter hits: Some(3)
//
// `rbe` also runs the tests at the bottom of this file.

use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Default)]
struct TypeMap {
    values: HashMap<TypeId, Box<dyn Any>>,
}

impl TypeMap {
    fn insert<T: Any>(&mut self, value: T) -> Option<T> {
        todo!()
    }

    fn get<T: Any>(&self) -> Option<&T> {
        todo!()
    }

    fn get_mut<T: Any>(&mut self) -> Option<&mut T> {
        todo!()
    }

    fn remove<T: Any>(&mut self) -> Option<T> {
        todo!()
    }
}

trait Plugin {
    fn name(&self) -> &str;
    fn as_any(&self) -> &dyn Any;
}

struct Echo;

struct Counter {
    hits: u32,
}

impl Plugin for Echo {
    fn name(&self) -> &str {
        "echo"
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Plugin for Counter {
    fn name(&self) -> &str {
        "counter"
    }
    fn as_any(&self) -> &dyn Any {
        todo!()
    }
}

// The hits of the first `Counter` among the plugins, if there is one.
fn find_counter(plugins: &[Box<dyn Plugin>]) -> Option<u32> {
    todo!()
}

fn main() {
    let mut map = TypeMap::default();
    map.insert(String::from("config"));
    map.insert(42u32);
    println!("{:?} {:?}", map.get::<String>(), map.get::<u32>());

    let plugins: Vec<Box<dyn Plugin>> = vec![Box::new(Echo), Box::new(Counter { hits: 3 })];
    let names: Vec<&str> = plugins.iter().map(|p| p.name()).collect();
    println!("{names:?}, counter hits: {:?}", find_counter(&plugins));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_value_per_type() {
        let mut map = TypeMap::default();
        assert_eq!(map.insert(1u8), None);
        assert_eq!(map.insert(2u8), Some(1));
        assert_eq!(map.insert(7i32), None);
        assert_eq!(map.insert(vec!["a"]), None);
        assert_eq!(map.get::<u8>(), Some(&2));
        assert_eq!(map.get::<i32>(), Some(&7));
        assert_eq!(map.get::<u16>(), None);
        map.get_mut::<Vec<&str>>().unwrap().push("b");
        assert_eq!(map.get::<Vec<&str>>().unwrap(), &["a", "b"]);
        assert_eq!(map.remove::<i32>(), Some(7));
        assert_eq!(map.remove::<i32>(), None);
        assert_eq!(map.get::<u8>(), Some(&2));
    }

    #[test]
    fn plugins() {
        let plugins: Vec<Box<dyn Plugin>> = vec![
            Box::new(Echo),
            Box::new(Counter { hits: 5 }),
            Box::new(Counter { hits: 9 }),
        ];
        assert_eq!(find_counter(&plugins), Some(5));
        assert_eq!(find_counter(&plugins[..1]), None);
        assert!(plugins[0].as_any().is::<Echo>());
        assert!(!plugins[1].as_any().is::<Echo>());
    }
}
