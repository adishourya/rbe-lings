`HashMap` is Python's `dict`: look something up by its key.

<!-- page -->

### When to use which

- `HashMap`: the normal choice. The order is random.
- `BTreeMap`: if you want the keys sorted.
- `Vec` of pairs: for a handful of items, simple and fast.
- A **struct**, if you know all the keys beforehand. In Python you'd often use a `dict` for
  `{"name": ..., "age": ...}`; in Rust that's a struct.

`map.entry(key).or_insert(0)` is the one to remember: "give me what's there, and put 0 there first
if there's nothing yet". Like `defaultdict`.

### In C, and why Rust differs

C has no usable one in its standard library, so everybody writes their own or searches through an
array.

Why is the order different every time you run it? For safety. If the way of storing were
predictable, an attacker could send thousands of keys that all land in the same spot, and make a web
server grind to a halt. So Rust mixes in a random number. This costs a little speed. If that bothers
you, and the keys come from yourself, you can choose another hash function. (Python also does this
for text, but keeps the order in which you added things.)
