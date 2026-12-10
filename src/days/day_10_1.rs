#[allow(unused_imports)]
use crate::utils::*;

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_10.txt");
    // let input = "";

    let groups = input.split("\n\n").map(byte_grid).to_vec();

    let result = groups
        .iter()
        .map(|group| {
            let robots = group.find_all(b'@');
            let shelters = group.find_all(b'S').to_vec();

            robots
                .map(|r| {
                    group
                        .dijkstra(r, &shelters, |c| *c != b'#')
                        .values()
                        .map(|path| path.cost)
                        .next_if_last()
                        .unwrap()
                })
                .sum::<usize>()
        })
        .product::<usize>();

    result!(result);
}
