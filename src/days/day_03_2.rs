#[allow(unused_imports)]
use crate::utils::*;

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_03.txt");
    //     let input = "#.###
    // .##.#
    // ##.##
    // .#.#.
    // .##.#";

    let grid = hashtag_grid(input);

    let mut result = 0;
    let mut iter = grid.pos_iter();
    while let Some(top) = iter.next() {
        for right in iter.clone() {
            // .#... //  top
            // ....# //     right
            // .....
            // #.... // left
            // ...#. //    bottom
            if right.x <= top.x {
                continue;
            }
            let top = top.cast::<isize>().unwrap();
            let right = right.cast::<isize>().unwrap();
            let delta_right = right - top;
            let delta_down = p2(-delta_right.y, delta_right.x);
            let bl = top + delta_down;
            let br = right + delta_down;
            if grid.get(bl) == Some(&true) && grid.get(br) == Some(&true) {
                result += 1;
            }
        }
    }

    result!(result);
}
