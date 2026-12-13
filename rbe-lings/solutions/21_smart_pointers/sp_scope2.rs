use std::thread;

fn brighten_rows(image: &mut [u8], width: usize, amounts: &[u8], rows_per_thread: usize) {
    assert_eq!(image.len(), width * amounts.len());
    let block = width * rows_per_thread;
    thread::scope(|s| {
        // `chunks_mut` hands out non-overlapping `&mut [u8]` blocks, which is what lets each
        // thread write without a lock: the borrow checker can see nobody else holds that part.
        // The matching `amounts` come from plain `chunks` of the shared `&[u8]`.
        for (pixels, amounts) in image.chunks_mut(block).zip(amounts.chunks(rows_per_thread)) {
            // `move` moves the two slice references in; the data itself stays where it is.
            s.spawn(move || {
                for (row, &amount) in pixels.chunks_mut(width).zip(amounts) {
                    for p in row {
                        *p = p.saturating_add(amount);
                    }
                }
            });
        }
    });
}

fn main() {
    let mut image = vec![10u8; 3 * 4];
    brighten_rows(&mut image, 4, &[0, 100, 250], 2);
    for row in image.chunks(4) {
        println!("{row:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(image: &[u8], width: usize, amounts: &[u8]) -> Vec<u8> {
        image
            .iter()
            .enumerate()
            .map(|(i, &p)| p.saturating_add(amounts[i / width]))
            .collect()
    }

    #[test]
    fn small() {
        let mut img = vec![10u8; 12];
        brighten_rows(&mut img, 4, &[0, 100, 250], 2);
        assert_eq!(
            img,
            [10, 10, 10, 10, 110, 110, 110, 110, 255, 255, 255, 255]
        );
    }

    #[test]
    fn matches_sequential() {
        let (width, height) = (37, 101);
        let img: Vec<u8> = (0..width * height).map(|i| (i * 31 % 256) as u8).collect();
        let amounts: Vec<u8> = (0..height).map(|r| (r * 17 % 256) as u8).collect();
        let expected = reference(&img, width, &amounts);
        for rows_per_thread in [1, 3, 10, 101, 500] {
            let mut out = img.clone();
            brighten_rows(&mut out, width, &amounts, rows_per_thread);
            assert_eq!(out, expected, "rows_per_thread = {rows_per_thread}");
        }
    }
}
