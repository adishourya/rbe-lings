use std::borrow::Cow;

fn escape_html(s: &str) -> Cow<'_, str> {
    // Scan first: in the common case there is nothing to do and we hand back the input itself.
    if !s.contains(['&', '<', '>']) {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
    Cow::Owned(out)
}

fn status_text(code: u16) -> Cow<'static, str> {
    // Literals are `&'static str`, so the common answers cost no allocation; `.into()` picks
    // `Cow::Borrowed` for a `&str` and `Cow::Owned` for a `String`.
    match code {
        200 => "OK".into(),
        404 => "Not Found".into(),
        500 => "Internal Server Error".into(),
        _ => format!("status {code}").into(),
    }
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
