use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Default)]
struct TypeMap {
    values: HashMap<TypeId, Box<dyn Any>>,
}

impl TypeMap {
    fn insert<T: Any>(&mut self, value: T) -> Option<T> {
        // The key and the boxed value's type always agree, so the downcast can't fail; `ok()`
        // just turns the impossible case into `None` instead of a panic.
        self.values
            .insert(TypeId::of::<T>(), Box::new(value))
            .and_then(|old| old.downcast::<T>().ok())
            .map(|boxed| *boxed)
    }

    fn get<T: Any>(&self) -> Option<&T> {
        self.values.get(&TypeId::of::<T>())?.downcast_ref::<T>()
    }

    fn get_mut<T: Any>(&mut self) -> Option<&mut T> {
        self.values.get_mut(&TypeId::of::<T>())?.downcast_mut::<T>()
    }

    fn remove<T: Any>(&mut self) -> Option<T> {
        let boxed = self.values.remove(&TypeId::of::<T>())?;
        boxed.downcast::<T>().ok().map(|b| *b)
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
        // `&Counter` coerces to `&dyn Any` here, where the concrete type is still known.
        self
    }
}

// The hits of the first `Counter` among the plugins, if there is one.
fn find_counter(plugins: &[Box<dyn Plugin>]) -> Option<u32> {
    plugins
        .iter()
        .find_map(|p| p.as_any().downcast_ref::<Counter>())
        .map(|c| c.hits)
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
