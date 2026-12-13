// Practises: enums whose variants carry data (unit-like, tuple-like, struct-like) and `match`.
// RBE: Custom Types → Enums

enum WebEvent {
    PageLoad,
    PageUnload,
    KeyPress(char),
    Paste(String),
    Click { x: i64, y: i64 },
}

fn inspect(event: WebEvent) -> String {
    // Return:
    //   PageLoad          -> "page loaded"
    //   PageUnload        -> "page unloaded"
    //   KeyPress('x')     -> "pressed 'x'"
    //   Paste("my text")  -> "pasted \"my text\""
    //   Click { x: 20, y: 80 } -> "clicked at x=20, y=80"
    match event {
        WebEvent::PageLoad => "page loaded".to_string(),
        // TODO: the remaining variants. The compiler will complain until every variant is handled.
    }
}

fn main() {
    println!("{}", inspect(WebEvent::Click { x: 1, y: 2 }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_events() {
        assert_eq!(inspect(WebEvent::PageLoad), "page loaded");
        assert_eq!(inspect(WebEvent::PageUnload), "page unloaded");
        assert_eq!(inspect(WebEvent::KeyPress('x')), "pressed 'x'");
        assert_eq!(
            inspect(WebEvent::Paste("my text".to_owned())),
            "pasted \"my text\""
        );
        assert_eq!(
            inspect(WebEvent::Click { x: 20, y: 80 }),
            "clicked at x=20, y=80"
        );
    }
}
