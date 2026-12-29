// GOAL
//   Practise giving each scoped thread its own disjoint `&mut` part of a buffer with `chunks_mut`,
//   so threads write in place with no lock at all.
//
//   An image is stored row by row in one `Vec<u8>` (`width` bytes per row).
//
// DO
//   1. Fill in `brighten_rows`: add `amounts[r]` to every pixel of row `r` (saturating at 255), in
//      place, using scoped threads. Give each thread a block of `rows_per_thread` whole rows.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   [10, 10, 10, 10]
//   [110, 110, 110, 110]
//   [255, 255, 255, 255]
//
// `rbe` also runs the tests at the bottom of this file.

use std::thread;

fn brighten_rows(image: &mut [u8], width: usize, amounts: &[u8], rows_per_thread: usize) {
    assert_eq!(image.len(), width * amounts.len());
    todo!()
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
