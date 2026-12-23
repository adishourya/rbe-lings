use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn fetch_price(item: String) -> Result<i32, String> {
    sleep(Duration::from_millis(50)).await;
    match item.as_str() {
        "tea" => Ok(350),
        "cake" => Ok(405),
        _ => Err(format!("no {item}")),
    }
}

async fn total(items: &[&str]) -> Result<i32, String> {
    let mut tasks = Vec::new();
    for item in items {
        tasks.push(tokio::spawn(fetch_price(item.to_string())));
    }
    let mut sum = 0;
    for task in tasks {
        sum += task.await.unwrap()?;
    }
    Ok(sum)
}

fn main() {
    let runtime = tokio::runtime::Runtime::new().unwrap(); // what #[tokio::main] does for you
    let start = Instant::now();
    let sum = runtime.block_on(total(&["tea", "cake", "tea"]));
    println!("{sum:?} {}", start.elapsed().as_millis() < 140);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let start = Instant::now();
        assert_eq!(runtime.block_on(total(&["tea"; 20])), Ok(7000));
        assert!(
            start.elapsed().as_millis() < 600,
            "one after the other? That takes 1000 ms"
        );
        assert_eq!(
            runtime.block_on(total(&["tea", "soup"])),
            Err(String::from("no soup"))
        );
    }
}
