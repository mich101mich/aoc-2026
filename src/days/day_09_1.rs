#[allow(unused_imports)]
use crate::utils::*;

fn has_dir(c: u8, dir: Dir) -> Option<bool> {
    let ret = match c {
        b'#' => false,
        b'.' => return None,
        b'|' => matches!(dir, Dir::Up | Dir::Down),
        b'-' => matches!(dir, Dir::Left | Dir::Right),
        b'F' => matches!(dir, Dir::Right | Dir::Down),
        b'7' => matches!(dir, Dir::Left | Dir::Down),
        b'L' => matches!(dir, Dir::Up | Dir::Right),
        b'J' => matches!(dir, Dir::Up | Dir::Left),
        _ => unreachable!(),
    };
    Some(ret)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Signature(u8);

impl Signature {
    fn from_iter(iter: impl Iterator<Item = Dir>) -> Option<Self> {
        let mut s = 0u8;
        for dir in iter {
            s |= 1u8 << (dir as u32);
        }
        (s.count_ones() == 2).then_some(Self(s))
    }
}

fn print_time(c: u8) -> usize {
    match c {
        b'#' => 0,
        b'.' => 0,
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => unreachable!(),
    }
}

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_09.txt");
    //     let input = "...#..
    // ......
    // F...F.
    // L..7..
    // ......
    // ...#..";
    //     let input = "..........
    // .|.F..|...
    // ..|....-..
    // ...L.F-..J
    // L...#...-.
    // .....-...|
    // ..7#L..|..
    // |.........
    // ..||..-.-.
    // ..........";

    let mut grid = byte_grid(input);

    const POSSIBLE: &[u8; 6] = b"|-F7LJ";

    let mut signature_map = HashMap::<Signature, u8>::new();
    for &c in POSSIBLE {
        let s =
            Signature::from_iter(Dir::all().filter(|dir| has_dir(c, *dir) == Some(true))).unwrap();
        signature_map.insert(s, c);
    }

    let mut update_queue = grid.find_all(b'.').to_vec();

    while let Some(pos) = update_queue.pop() {
        if grid[pos] != b'.' {
            continue; // already found
        }

        let known_dirs = Dir::all().filter(|d| {
            let Some(p) = d.bounded_add(pos, grid.bounds()) else {
                return false;
            };
            has_dir(grid[p], d.opposite()) == Some(true)
        });
        let signature_from_known = Signature::from_iter(known_dirs);

        let not_blocked_dirs = Dir::all().filter(|d| {
            let Some(p) = d.bounded_add(pos, grid.bounds()) else {
                return false;
            };
            has_dir(grid[p], d.opposite()).is_none_or(|v| v)
        });
        let signature_from_not_blocked = Signature::from_iter(not_blocked_dirs);

        let Some(s) = signature_from_known.or(signature_from_not_blocked) else {
            continue;
        };

        let inserted = signature_map[&s];
        // println!("Setting {pos:?} to {}", inserted as char);
        grid[pos] = inserted;
        update_queue.extend(grid.manhattan().get_all_neighbors(pos));
    }

    // grid.print();

    let result = grid
        .grid_iter_index()
        .map(|(pos, c)| print_time(*c) * (1 + pos.y + 1000 * pos.x))
        .sum::<usize>();
    result!(result);
}
