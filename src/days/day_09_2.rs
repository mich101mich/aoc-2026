#[allow(unused_imports)]
use crate::utils::*;

const fn to_dir_set(c: u8) -> DirSet {
    match c {
        b'#' => DirSet::new(),
        b'.' => DirSet::all(),
        b'|' => DirSet::new().with(Dir::Up).with(Dir::Down),
        b'-' => DirSet::new().with(Dir::Left).with(Dir::Right),
        b'F' => DirSet::new().with(Dir::Right).with(Dir::Down),
        b'7' => DirSet::new().with(Dir::Left).with(Dir::Down),
        b'L' => DirSet::new().with(Dir::Up).with(Dir::Right),
        b'J' => DirSet::new().with(Dir::Up).with(Dir::Left),
        _ => unreachable!(),
    }
}

const ALL_WIRES: &[u8; 6] = b"|-F7LJ";

const DIR_SET_MAP: [Option<u8>; 16] = const {
    let mut m = [None; 16];

    let mut i = 0;
    while i < 6 {
        let c = ALL_WIRES[i];
        m[to_dir_set(c).to_num() as usize] = Some(c);
        i += 1;
    }

    m
};

const fn from_dir_set(s: DirSet) -> Option<u8> {
    DIR_SET_MAP[s.to_num() as usize]
}

const fn print_time(c: u8) -> usize {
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

#[derive(Debug, Clone, Copy)]
struct Cell {
    /// The ascii char of the cell, e.g. b'F'
    value: u8,
    /// The neighbors that the cell can connect to, aka in bounds and either '.' or a wire facing this way
    can_connect: DirSet,
    /// The neighbors that the cell has to connect to, aka a wire facing this way
    must_connect: DirSet,
}

impl Cell {
    fn new(value: u8) -> Self {
        Cell {
            value,
            can_connect: DirSet::new(),
            must_connect: DirSet::new(),
        }
    }
    fn is_unknown(&self) -> bool {
        self.value == b'.'
    }
    fn can_be_known(&self) -> bool {
        self.is_unknown() && (self.can_connect.len() == 2 || self.must_connect.len() == 2)
    }
    fn is_valid(&self) -> bool {
        if !self.is_unknown() {
            return true; // filled cell is always valid
        }
        self.can_connect.len() >= 2 && self.must_connect.len() <= 2
    }

    fn can_place(&self, value: u8) -> bool {
        let set = to_dir_set(value);
        self.is_unknown()
            && set.is_subset_of(&self.can_connect)
            && self.must_connect.is_subset_of(&set)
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

    let grid = byte_grid(input);

    let mut grid = grid.map(|c| Cell::new(*c));

    let expected_len = grid.count_with(|c| c.value != b'#');

    let (w, h) = grid.size();
    for y in 0..h {
        for x in 0..w {
            update_cell_state(&mut grid, p2(x, y));
        }
    }

    // println!("After init:");
    // grid.print_any(|c| format!("{}{}{}  ", c.value as char, c.can_connect, c.must_connect));

    let result = fill_deterministic(&mut grid, &mut Vec::new());

    // println!("After deterministic:");
    // grid.print_any(|c| format!("{}{}{}  ", c.value as char, c.can_connect, c.must_connect));

    assert_eq!(result, FillResult::Unfinished);

    let mut path_visited = grid.map(|_| false);
    let mut inserted = Vec::<Point>::new();
    let solved = try_solve(&mut grid, &mut path_visited, &mut inserted, expected_len);

    // println!("Final:");
    grid.print_any(|c| c.value as char);
    // grid.print_any(|c| format!("{}{}{}  ", c.value as char, c.can_connect, c.must_connect));

    assert!(solved);

    let result = grid
        .grid_iter_index()
        .map(|(pos, c)| print_time(c.value) * (1 + pos.y + 1000 * pos.x))
        .sum::<usize>();
    result!(result);
}

fn try_solve(
    grid: &mut Grid<Cell>,
    path_visited: &mut Grid<bool>,
    inserted: &mut Vec<Point>,
    expected_len: usize,
) -> bool {
    loop {
        let unknowns = grid
            .grid_iter_index()
            .filter(|(_, c)| c.is_unknown())
            .map(|(pos, _)| pos)
            .to_vec();

        for pos in unknowns {
            if grid[pos].value != b'.' {
                continue;
            }

            let start_len = inserted.len();

            let possible = ALL_WIRES.iter().copied().filter(|&value| {
                if !set_value(grid, pos, value, inserted, None) {
                    return false;
                }

                let result = fill_deterministic(grid, inserted) != FillResult::Invalid
                    && paths_valid(grid, &inserted[start_len..], path_visited, expected_len);

                backtrack(grid, inserted, start_len);
                result
            });

            let NextIfLastResult::Last(value) = possible.next_if_last() else {
                continue;
            };
            assert!(set_value(grid, pos, value, inserted, None));
            if fill_deterministic(grid, inserted) == FillResult::Done {
                return true;
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FillResult {
    Done,
    Unfinished,
    Invalid,
}

fn fill_deterministic(grid: &mut Grid<Cell>, inserted: &mut Vec<Point>) -> FillResult {
    let mut remaining_unknown = 0;
    let mut update_queue = Vec::<Point>::new();
    for (pos, cell) in grid.grid_iter_index() {
        if !cell.is_valid() {
            return FillResult::Invalid;
        }
        if cell.is_unknown() {
            remaining_unknown += 1;

            if cell.can_be_known() {
                update_queue.push(pos);
            }
        }
    }

    while let Some(pos) = update_queue.pop() {
        let cell = grid[pos];
        if !cell.is_unknown() {
            continue; // already found
        }

        let Some(value) = from_dir_set(cell.can_connect).or(from_dir_set(cell.must_connect)) else {
            continue;
        };

        if !set_value(grid, pos, value, inserted, Some(&mut update_queue)) {
            return FillResult::Invalid;
        }
        remaining_unknown -= 1;
    }

    if remaining_unknown == 0 {
        FillResult::Done
    } else {
        FillResult::Unfinished
    }
}

fn set_value(
    grid: &mut Grid<Cell>,
    pos: Point,
    value: u8,
    inserted: &mut Vec<Point>,
    mut update_queue: Option<&mut Vec<Point>>,
) -> bool {
    if !grid[pos].can_place(value) {
        // println!(
        //     "set_value: can't place {} at {},{}",
        //     value as char, pos.x, pos.y
        // );
        return false;
    }

    let queue_len = update_queue.as_ref().map(|q| q.len()).unwrap_or(0);

    let current_set = to_dir_set(value);
    let mut is_valid = true;
    for dir in Dir::all() {
        let Some(other) = grid.checked_move(pos, dir) else {
            continue;
        };
        if !grid[other].is_unknown() {
            continue;
        }
        let this_way = dir.opposite();

        let cell = &mut grid[other];
        let in_queue = cell.can_be_known();

        cell.can_connect.set_to(this_way, current_set.contains(dir));
        cell.must_connect
            .set_to(this_way, current_set.contains(dir));

        if !cell.is_valid() {
            // println!(
            //     "set_value: Placing {} at {},{} makes {} neighbor invalid",
            //     value as char,
            //     pos.x,
            //     pos.y,
            //     dir.to_char_arrow()
            // );
            is_valid = false;
            break;
        }

        if let Some(update_queue) = update_queue.as_mut()
            && !in_queue
            && cell.can_be_known()
        {
            update_queue.push(other);
        }
    }

    if !is_valid {
        update_cell_state(grid, pos);

        if let Some(update_queue) = update_queue {
            update_queue.truncate(queue_len);
        }

        return false;
    }

    grid[pos] = Cell::new(value);
    // println!("Placing {} at {},{}", value as char, pos.x, pos.y);
    inserted.push(pos);

    true
}

fn backtrack(grid: &mut Grid<Cell>, inserted: &mut Vec<Point>, target_len: usize) {
    // println!(
    //     "Backtracking the last {} points",
    //     inserted.len() - target_len
    // );

    for pos in &inserted[target_len..] {
        grid[pos] = Cell::new(b'.');
    }

    for pos in inserted.drain(target_len..) {
        update_cell_state(grid, pos);
    }
}

fn update_cell_state(grid: &mut Grid<Cell>, pos: cgmath::Vector2<usize>) {
    if !grid[pos].is_unknown() {
        return;
    }

    for dir in Dir::all() {
        let Some(other) = grid.checked_move(pos, dir) else {
            continue;
        };
        if grid[other].value == b'#' {
            continue;
        }

        let this_way = dir.opposite();

        if grid[other].is_unknown() {
            grid[other].can_connect.insert(this_way);
            grid[other].must_connect.remove(this_way);
            grid[pos].can_connect.insert(dir);
        } else if to_dir_set(grid[other].value).contains(this_way) {
            grid[pos].can_connect.insert(dir);
            grid[pos].must_connect.insert(dir);
        }
    }
}

fn paths_valid(
    grid: &Grid<Cell>,
    relevant: &[Point],
    path_visited: &mut Grid<bool>,
    expected_len: usize,
) -> bool {
    path_visited.fill(false);

    for &pos in relevant {
        if grid[pos].value == b'#' || path_visited[pos] {
            continue;
        }

        if let Some(loop_len) = path_is_loop(grid, path_visited, pos) {
            return loop_len == expected_len;
        }
    }

    true
}

fn path_is_loop(grid: &Grid<Cell>, path_visited: &mut Grid<bool>, start: Point) -> Option<usize> {
    if grid[start].value == b'.' {
        return None;
    }

    path_visited[start] = true;

    for start_dir in to_dir_set(grid[start].value) {
        let mut pos = start + start_dir;
        let mut here_dir = start_dir;
        let mut len = 1;

        loop {
            if pos == start {
                return Some(len);
            }
            path_visited[pos] = true;

            if grid[pos].value == b'.' {
                break;
            }
            let set = to_dir_set(grid[pos].value);
            let next_dir = set
                .iter()
                .filter(|d| *d != here_dir.opposite())
                .next_if_last()
                .unwrap();

            pos += next_dir;
            here_dir = next_dir;
            len += 1;
        }
    }
    None
}
