#[allow(unused_imports)]
use crate::utils::*;

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_04.txt");
    // let input = "";

    // let mut grid = _grid(input);

    let result = input
        .lines()
        .map(|l| {
            let l = l.as_bytes();
            for len in 1..l.len() {
                let is_valid = (0..len).all(|offset| {
                    let mut colors = (0..)
                        .map_while(move |i| l.get(i * len + offset))
                        .copied()
                        .filter(|c| *c != b'?');

                    let Some(c) = colors.next() else {
                        // all '?' => we can choose any, so the offset is valid
                        return true;
                    };
                    colors.all(|next| next == c)
                });
                if is_valid {
                    return len;
                }
            }
            l.len()
        })
        .sum::<usize>();

    result!(result);
}
