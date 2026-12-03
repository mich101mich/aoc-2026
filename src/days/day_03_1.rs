#[allow(unused_imports)]
use crate::utils::*;

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_03.txt");
    // let input = "";

    let grid = hashtag_grid(input);
    let (w, h) = grid.size();

    let mut result = 0;
    for pos in grid.pos_iter() {
        let max_width = (h - pos.y).min(w - pos.x);
        for w in 1..max_width {
            if grid[p2(pos.x + w, pos.y)]
                && grid[p2(pos.x, pos.y + w)]
                && grid[p2(pos.x + w, pos.y + w)]
            {
                result += 1;
            }
        }
    }

    result!(result);
}
