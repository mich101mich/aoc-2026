use std::cmp::Reverse;

#[allow(unused_imports)]
use crate::utils::*;

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_01.txt");
    // let input = "";

    let mut counts: HashMap<isize, i32> = HashMap::new();
    for id in input.lines().map(parse) {
        *counts.entry(id).or_default() += 1;
    }

    let mut counts = counts.into_iter().to_vec();
    counts.sort_by_key(|c| Reverse(c.1));

    let result: isize = counts.into_iter().take(3).map(|(id, _)| id).product();

    result!(result);
}
