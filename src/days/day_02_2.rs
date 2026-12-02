#[allow(unused_imports)]
use crate::utils::*;

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_02.txt");
    // let input = "";

    // let mut grid = _grid(input);

    const PATH: &[u8; 6] = b"roygbv";
    let pos_of = PATH.iter().enumerate().map(|(i, c)| (*c, i)).to_map();

    let mut counts = [0; PATH.len()];
    for c in input.as_bytes() {
        counts[pos_of[c]] += 1;
    }

    let mut pos = pos_of[&b'r'];
    let mut traveled = 0;
    while let Some(next_pos) = (pos + 1..=pos + PATH.len())
        .rev()
        .find(|i| counts[*i % PATH.len()] > 0)
    {
        traveled += next_pos - pos;
        counts[next_pos % PATH.len()] -= 1;
        pos = next_pos;
    }

    result!(traveled);
}
