#[allow(unused_imports)]
use crate::utils::*;

type State = [Point; 12];

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_10.txt");
    // let input = "";

    let groups = input.split("\n\n").map(byte_grid).to_vec();

    let result = groups
        .iter()
        .enumerate()
        .map(|(i, group)| {
            let robots = group.find_all(b'@').to_vec();
            let shelters = group.find_all(b'S').to_vec();

            let n = robots.len();

            let robots: State = std::array::from_fn(|i| robots.get(i).copied().unwrap_or(p2(0, 0)));

            let shelters: State =
                std::array::from_fn(|i| shelters.get(i).copied().unwrap_or(p2(0, 0)));

            let mut dists = group.map(|_| 0usize);
            let dist_positions = group
                .grid_iter_index()
                .filter(|(_, v)| **v != b'#')
                .map(|(pos, _)| pos)
                .to_vec();

            for start in &shelters {
                let paths = group.dijkstra(*start, &dist_positions, |v| *v != b'#');
                for (end, path) in paths {
                    dists[end] = path.cost;
                }
            }

            let ret = a_star_search(
                |pos, out| {
                    for dir in Dir::all() {
                        let mut next = [p2(0, 0); 12];
                        for i in 0..n {
                            let pos = pos[i];
                            let target = pos + dir;
                            next[i] = if group[target] == b'#' { pos } else { target };
                        }
                        out.push((next, 1));
                    }
                },
                robots,
                shelters,
                |pos| pos.iter().map(|pos| dists[pos]).sum::<usize>(),
            )
            .unwrap()
            .cost;

            pv!(i, ret);

            ret
        })
        .product::<usize>();

    result!(result);
}
