#[allow(unused_imports)]
use crate::utils::*;

type State = [(u8, u8); 12];

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_10.txt");
    // let input = "";

    let groups = input.split("\n\n").map(byte_grid).to_vec();

    let result = groups
        .par_iter()
        .enumerate()
        .map(|(i, group)| {
            let robots = group.find_all(b'@').to_vec();
            let shelters = group.find_all(b'S').to_vec();

            let n = robots.len();

            let robots: State = std::array::from_fn(|i| {
                let r = robots.get(i).copied().unwrap_or(p2(0, 0));
                (r.x as u8, r.y as u8)
            });

            let shelters: State = std::array::from_fn(|i| {
                let r = shelters.get(i).copied().unwrap_or(p2(0, 0));
                (r.x as u8, r.y as u8)
            });

            let mut seen = HashSet::<State>::new();
            let mut current_states = vec![robots];
            let mut next_states = vec![];

            let mut step = 0usize;
            'outer: loop {
                step += 1;
                for pos in &current_states {
                    for dir in Dir::all() {
                        let mut next = State::default();
                        for i in 0..n {
                            let pos = p2(pos[i].0, pos[i].1);
                            let target = pos + dir;
                            let next_pos = if group[target] == b'#' { pos } else { target };
                            next[i] = (next_pos.x as u8, next_pos.y as u8);
                        }
                        if next == shelters {
                            pv!(i, step);
                            break 'outer step;
                        }
                        if seen.insert(next) {
                            next_states.push(next);
                        }
                    }
                }
                swap!(current_states, next_states);
                next_states.clear();
            }
        })
        .product::<usize>();

    result!(result);
}
