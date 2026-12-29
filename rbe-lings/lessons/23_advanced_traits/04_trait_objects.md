# Trait objects in depth

Chapter 14 introduced `Box<dyn Trait>` as "a pointer to something that implements `Trait`". This
lesson looks at what that pointer actually is, what it costs, and how to get the concrete
type back out with `dyn Any`.

## Fat pointers

A `&u64` is one machine word: an address. A `&dyn Display` is **two** words:

1. a *data pointer* to the value (the `u64`, the `String`, ...), and
2. a *vtable pointer* to a static table the compiler generated for that (type, trait) pair.

```rust
use std::fmt::Display;
use std::mem::size_of;

fn main() {
    let w = size_of::<usize>();
    println!("{}", size_of::<&u64>() / w);          // 1
    println!("{}", size_of::<&dyn Display>() / w);  // 2
    println!("{}", size_of::<Box<dyn Display>>() / w); // 2: Box is a pointer too
    println!("{}", size_of::<&[u8]>() / w);         // 2: slices are fat as well (ptr + len)
    println!("{}", size_of::<&str>() / w);          // 2
    println!("{}", size_of::<Option<Box<dyn Display>>>() / w); // still 2: null is the None
}
```

Pointers to **dynamically sized types** (DSTs: `dyn Trait`, `[T]`, `str`) are fat, because
the pointee alone doesn't say how big it is or what to do with it. For slices the extra word
is the length; for trait objects it's the vtable.

## The vtable

For each concrete type used as a `dyn Trait`, the compiler emits one vtable containing:

- the type's `drop_in_place` function (so `Box<dyn Trait>` knows how to drop its contents),
- its `size` and `align` (so the box can be deallocated, and `size_of_val` works),
- one function pointer per trait method, in declaration order (supertrait methods included).

A call `shape.area()` on a `&dyn Shape` becomes "load the `area` slot from the vtable, call
it with the data pointer". That's **dynamic dispatch**: one indirect call, which also blocks
inlining. Generics (`fn f<T: Shape>(t: &T)`) instead use **static dispatch**: a separate copy of
`f` per type, with direct calls the optimiser can inline. Trait objects trade a little speed
for one copy of the code and the ability to mix types in one collection.

```rust
use std::mem::{size_of_val, align_of_val};

trait Shape { fn area(&self) -> f64; }
struct Dot;
struct Rect { w: f64, h: f64 }
impl Shape for Dot { fn area(&self) -> f64 { 0.0 } }
impl Shape for Rect { fn area(&self) -> f64 { self.w * self.h } }

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Dot), Box::new(Rect { w: 2.0, h: 3.0 })];
    for s in &shapes {
        // size_of_val reads the size out of the vtable.
        println!("area {} size {} align {}", s.area(), size_of_val(&**s), align_of_val(&**s));
    }
}
```

`Dot` is zero-sized and `Rect` is 16 bytes, yet both live in the same `Vec`: each element is
a fat pointer, the same size whatever it points to.

## `dyn Any` and downcasting

`std::any::Any` is implemented for every `'static` type. Its one method, `type_id`, returns a
unique `TypeId`, and on top of it `dyn Any` offers checked downcasts:

```rust
use std::any::Any;

fn describe(value: &dyn Any) -> String {
    if let Some(n) = value.downcast_ref::<i32>() {
        format!("an i32: {n}")
    } else if let Some(s) = value.downcast_ref::<String>() {
        format!("a String of length {}", s.len())
    } else {
        "something else".to_string()
    }
}

fn main() {
    println!("{}", describe(&42));
    println!("{}", describe(&String::from("hi")));
    println!("{}", describe(&1.5));
    let boxed: Box<dyn Any> = Box::new(7u8);
    let back: Box<u8> = boxed.downcast::<u8>().unwrap(); // Err(original box) on a mismatch
    println!("{back}");
}
```

`downcast_ref::<T>` compares `TypeId`s and, on a match, casts the data pointer: no magic, no
unsafety you have to write. `Box<dyn Any>::downcast` gives back ownership. You've used this
already: `std::thread::JoinHandle::join` returns a panic payload as `Box<dyn Any + Send>`.

### Your own trait plus `Any`

A `Box<dyn Plugin>` can't be downcast directly, because `dyn Plugin` isn't `dyn Any`. The
usual pattern is a method that exposes the value as `&dyn Any`:

```rust,ignore
trait Plugin: Any {
    fn name(&self) -> &str;
    fn as_any(&self) -> &dyn Any;
}
impl Plugin for Logger {
    fn name(&self) -> &str { "logger" }
    fn as_any(&self) -> &dyn Any { self }   // the unsizing coercion builds Logger's Any vtable
}
// plugin.as_any().downcast_ref::<Logger>()
```

(Since Rust 1.86, *trait upcasting* lets you write `plugin as &dyn Any` directly when `Any` is
a supertrait, so `as_any` is no longer needed on recent compilers.)

## Traps

- **`Any` needs `'static`.** A type holding a borrowed `&'a str` isn't `Any`: `TypeId` can't
  tell lifetimes apart, so allowing it would let you downcast to a longer lifetime.
- **Calling `type_id` through a smart pointer.** `Box<dyn Any>` is itself `'static` and so is
  itself `Any`. `boxed.type_id()` may resolve to the *box's* type id; write
  `(*boxed).type_id()` to ask the contents.
- **Downcasting is a design smell when overused.** If you keep matching on concrete types,
  an `enum` or a trait method is usually the better tool. Downcasting shines at boundaries
  (plugin systems, panic payloads, heterogeneous maps keyed by `TypeId`).

### See also

- The Reference: [Trait objects](https://doc.rust-lang.org/reference/types/trait-object.html) and [Dynamically sized types](https://doc.rust-lang.org/reference/dynamically-sized-types.html)
- [`std::any`](https://doc.rust-lang.org/std/any/index.html), [`Any::downcast_ref`](https://doc.rust-lang.org/std/any/trait.Any.html#method.downcast_ref-1)
- The Rustonomicon: [Exotically sized types](https://doc.rust-lang.org/nomicon/exotic-sizes.html)
- The Book: [Using trait objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
