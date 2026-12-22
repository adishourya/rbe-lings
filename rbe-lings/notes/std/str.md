Two types for text: `String` owns its text and can grow, `&str` is a view of text that belongs to
someone else. Compare a document you're writing with a finger pointing at a sentence.

<!-- page -->

### When to use which

- **Parameter**: `&str`. It accepts both.
- **Struct field**: `String`.
- **Returning new text**: `String`.
- **Returning part of the input**: `&str`.

### In C

```c
#include <string.h>
void greet(const char *name) {
    char buf[10] = "hello ";
    strcat(buf, name);           // a long name writes past the end of buf
}
```

Text in C is a pointer to bytes, up to the first zero byte. To know its length, you have to walk
through it. Whether you may change it, or must free it, isn't in the type.

### Why Rust does it this way

Two types, because there are two roles: owning and looking. `&str` holds a pointer *and* the length,
so taking a part out of the middle costs nothing. In C you'd have to copy it, or put a zero in the
original.

And why doesn't `s[0]` work? Because text is stored as UTF-8, where a character takes 1 to 4 bytes.
`"é"` has 2 bytes. Would `s[0]` be a byte, a character? Rust makes you say which: `s.as_bytes()[0]`
or `s.chars().next()`. Python hides this and may use up to 4 bytes per character for it. In C,
`s[0]` gives you half an `é`.
