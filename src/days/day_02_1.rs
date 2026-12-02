#[allow(unused_imports)]
use crate::utils::*;

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_02.txt");
    // let input = "";

    // let mut grid = _grid(input);

    let path = b"roygbv";
    let pos_of = path.iter().enumerate().map(|(i, c)| (*c, i)).to_map();

    let mut pos = pos_of[&b'r'];
    let mut traveled = 0;
    for next in input.as_bytes() {
        let next_pos = pos_of[next];
        if next_pos > pos {
            traveled += next_pos - pos;
        } else {
            traveled += (next_pos + 6) - pos;
        }
        pos = next_pos;
    }

    result!(traveled);
}
