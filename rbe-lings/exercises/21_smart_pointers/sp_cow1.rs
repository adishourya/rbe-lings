// GOAL
//   Practise returning `Cow<str>` to allocate only when the output differs from the input, and
//   `Cow<'static, str>` to mix string literals with formatted strings.
//
// DO
//   1. Fill in `escape_html`: replace `&`, `<` and `>` with `&amp;`, `&lt;` and `&gt;`. If there
//      is nothing to escape, return the input itself (no allocation).
//   2. Fill in `status_text`: known codes give a string literal (borrowed), anything else a
//      formatted `"status {code}"` (owned).
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   plain text
//   a &lt; b &amp;&amp; c
//   Not Found / status 418
//
// `rbe` also runs the tests at the bottom of this file.

use std::borrow::Cow;

fn escape_html(s: &str) -> Cow<'_, str> {
    todo!()
}

fn status_text(code: u16) -> Cow<'static, str> {
    // Known codes: 200 "OK", 404 "Not Found", 500 "Internal Server Error".
    todo!()
}

fn main() {
    for s in ["plain text", "a < b && c"] {
        println!("{}", escape_html(s));
    }
    println!("{} / {}", status_text(404), status_text(418));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes() {
        assert_eq!(escape_html("<b>&</b>"), "&lt;b&gt;&amp;&lt;/b&gt;");
        assert_eq!(escape_html("x > 1"), "x &gt; 1");
        assert!(matches!(escape_html("a & b"), Cow::Owned(_)));
    }

    #[test]
    fn borrows_when_clean() {
        let input = String::from("nothing to see");
        let out = escape_html(&input);
        assert!(matches!(out, Cow::Borrowed(_)));
        // Not just equal: the very same bytes.
        assert_eq!(out.as_ptr(), input.as_ptr());
        assert!(matches!(escape_html(""), Cow::Borrowed("")));
    }

    #[test]
    fn statuses() {
        assert!(matches!(status_text(200), Cow::Borrowed("OK")));
        assert!(matches!(
            status_text(500),
            Cow::Borrowed("Internal Server Error")
        ));
        assert_eq!(status_text(404), "Not Found");
        let other = status_text(418);
        assert_eq!(other, "status 418");
        assert!(matches!(other, Cow::Owned(_)));
        // `'static`, so it can outlive everything (e.g. be stored in an error type).
        let kept: Cow<'static, str> = status_text(301);
        assert_eq!(kept.into_owned(), "status 301");
    }
}
