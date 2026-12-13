enum WebEvent {
    PageLoad,
    PageUnload,
    KeyPress(char),
    Paste(String),
    Click { x: i64, y: i64 },
}

fn inspect(event: WebEvent) -> String {
    match event {
        WebEvent::PageLoad => "page loaded".to_string(),
        WebEvent::PageUnload => "page unloaded".to_string(),
        WebEvent::KeyPress(c) => format!("pressed '{c}'"),
        WebEvent::Paste(s) => format!("pasted \"{s}\""),
        WebEvent::Click { x, y } => format!("clicked at x={x}, y={y}"),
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
