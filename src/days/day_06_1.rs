#[allow(unused_imports)]
use crate::utils::*;

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_06.txt");
    //     let input = "7-8
    // 6-9,8
    // 1-4,6
    // 5-7,6,2
    // 9-2,4
    // 3-1
    // 8-3";

    let iter = input
        .lines()
        .map(|l| sscanf!(l, "{usize}-{CommaValues<usize>}").unwrap())
        .map(|(id, values)| (id, values.0));

    let mut neighbors: HashMap<usize, HashSet<usize>> = HashMap::new();

    for (id, direct) in iter {
        for &other in &direct {
            neighbors.entry(other).or_default().insert(id);
        }

        neighbors.entry(id).or_default().extend(direct);
    }

    // sanity check
    let corners = neighbors
        .iter()
        .filter(|(_, neigh)| neigh.len() == 2)
        .map(|(id, _)| *id)
        .to_vec();
    assert_eq!(corners.len(), 4);

    // declare any corner as the top-left corner
    let top_left = *corners.iter().min().unwrap();

    // declare any neighbor of top_left to be down, the other to be right
    let (down, right) = {
        let mut iter = neighbors[&top_left].iter().copied();
        let down = iter.next().unwrap();
        let right = iter.next().unwrap();
        if down < right {
            (down, right)
        } else {
            (right, down)
        }
    };

    fn remove_link(neighbors: &mut HashMap<usize, HashSet<usize>>, a: usize, b: usize) {
        assert!(neighbors.get_mut(&a).unwrap().remove(&b), "{a} -> {b}");
        assert!(neighbors.get_mut(&b).unwrap().remove(&a), "{b} -> {a}");
    }

    let mut grid = Grid::<usize>::new();
    grid.push(vec![top_left, right]);
    grid.push(vec![down]);

    remove_link(&mut neighbors, top_left, right);
    remove_link(&mut neighbors, top_left, down);

    for column in 0.. {
        // a c e?
        // b d?
        let a = grid[0][column];
        let b = grid[1][column];
        let c = grid[0][column + 1];

        assert!(neighbors[&a].is_empty());

        // find d? based on common neighbor of b and c
        let d = neighbors[&c]
            .intersection(&neighbors[&b])
            .copied()
            .next_if_last()
            .unwrap();
        grid[1].push(d);
        remove_link(&mut neighbors, c, d);
        remove_link(&mut neighbors, b, d);

        // find e? based on remaining neighbor of b
        let Some(e) = neighbors[&c].iter().copied().next_if_last().to_option() else {
            break; // end of row
        };

        grid[0].push(e);
        remove_link(&mut neighbors, c, e);
    }

    for row in 1.. {
        // fill next row based on current row

        let prev = grid[row][0];
        let Some(&start) = neighbors[&prev].iter().next_if_last().to_option() else {
            break; // reached final row
        };
        remove_link(&mut neighbors, prev, start);

        let mut next_row = Vec::with_capacity(grid.w());
        next_row.push(start);
        grid.push(next_row);

        for column in 0..(grid.w() - 1) {
            // a c
            // b d?
            let a = grid[row][column];
            let b = grid[row + 1][column];
            let c = grid[row][column + 1];

            assert!(neighbors[&a].is_empty());

            // find d? based on common neighbor of b and c
            let d = neighbors[&c]
                .intersection(&neighbors[&b])
                .copied()
                .next_if_last()
                .unwrap();
            grid[row + 1].push(d);
            remove_link(&mut neighbors, c, d);
            remove_link(&mut neighbors, b, d);
        }
    }

    // grid.print_any(|x| format!("{x} "));

    let (w, h) = grid.size();

    result!(grid[p2(w / 2, h / 2)]);
}
