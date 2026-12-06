#[allow(unused_imports)]
use crate::utils::*;

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_06.txt");
    #[allow(unused_variables)]
    let l1 = p2(47, 30);
    #[allow(unused_variables)]
    let l2 = p2(29, 59);
    #[allow(unused_variables)]
    let l3 = p2(56, 35);
    #[allow(unused_variables)]
    let target = 2026;

    //     let input = "7-8
    // 6-9,8
    // 1-4,6
    // 5-7,6,2
    // 9-2,4
    // 3-1
    // 8-3";
    //     let l1 = p2(11, 20);
    //     let l2 = p2(10, 22);
    //     let l3 = p2(12, 20);
    //     let target = 7;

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

    for orientation in 0..8 {
        if orientation == 3 {
            grid.reverse();
        }
        grid.rotate_clockwise();

        let old1 = grid.find(1).unwrap().cast::<isize>().unwrap();
        let old2 = grid.find(2).unwrap().cast::<isize>().unwrap();
        let old3 = grid.find(3).unwrap().cast::<isize>().unwrap();

        let offset = l1 - old1;
        let p2 = old2 + offset;
        let p3 = old3 + offset;
        if p2 != l2 || p3 != l3 {
            continue;
        }

        pv!(old1, old2, old3);
        let old_target = grid.find(target).unwrap().cast::<isize>().unwrap();
        let p_target = old_target + offset;
        result!(format!("{},{}", p_target.x, p_target.y));
        break;
    }
}
