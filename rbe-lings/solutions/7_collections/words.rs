fn initials(name: &str) -> String {
    let mut result = String::new();
    for word in name.split_whitespace() {
        for (i, c) in word.chars().enumerate() {
            if i == 0 {
                result.push_str(&format!("{c}"));
            }
        }
    }
    result
}

fn count_vowels(text: &str) -> i32 {
    let mut count = 0;
    for c in text.to_lowercase().chars() {
        match c {
            'a' | 'e' | 'i' | 'o' | 'u' => count += 1,
            _ => {}
        }
    }
    count
}

fn parse_line(line: &str) -> Option<(&str, &str)> {
    let Some((left, right)) = line.split_once(": ") else {
        return None;
    };
    Some((left.trim(), right.trim()))
}

fn main() {
    println!("{}", initials("Ada Lovelace"));
    println!("{}", count_vowels("Apple pie"));
    println!("{:?} {:?}", parse_line("Tea:  green "), parse_line("Tea"));
}
