#[allow(unused_imports)]
use crate::utils::*;

type Name = &'static str;

#[derive(Debug, Clone, Copy, FromScanf)]
#[sscanf("{name} is {location}")]
struct Description {
    name: &'static str,
    location: LocationDescription,
}

#[derive(Debug, Clone, Copy, FromScanf)]
enum LocationDescription {
    #[sscanf("at {},{}")]
    At(isize, isize),
    #[sscanf("{dx},{dy} from {target}")]
    Relative { dx: isize, dy: isize, target: Name },
    #[sscanf("between {} and {}")]
    Between(&'static str, &'static str),
}

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../input/current.txt");
    // let input = "";

    /// Data structure to represent groups of nodes with the relative edges between them.
    struct ParentMap(HashMap<Name, (Name, PointI)>); // node => (parent, offset from parent)
    impl ParentMap {
        /// Returns the root node of the tree that `x` is in, alongside the relative offset
        /// from that root.
        fn get(&mut self, x: Name) -> (Name, PointI) {
            let (parent, x_to_parent) = self.0.get(x).copied().unwrap_or((x, p2(0, 0)));
            if x == parent {
                return (x, x_to_parent);
            }
            let (root, parent_to_root) = self.get(parent);
            let x_to_root = x_to_parent + parent_to_root;

            // flatten the tree to avoid repeated recursion
            *self.0.get_mut(x).unwrap() = (root, x_to_root);

            (root, x_to_root)
        }

        /// Joins the two groups that `a` and `b` are in, adding the relative offset `delta`
        /// between them.
        fn join(&mut self, a: Name, b: Name, delta: PointI) -> bool {
            let (a_root, a_to_a_root) = self.get(a);
            let (b_root, b_to_b_root) = self.get(b);
            if a_root == b_root {
                return false;
            }

            //   a    --delta-->    b
            //   ^                  ^
            //a_to_a_root      b_to_b_root
            //   |                  |
            // a_root  <--?-->   b_root
            let b_to_a_root = a_to_a_root + delta;
            let a_root_to_b_root = b_to_a_root - b_to_b_root;

            if a_root < b_root {
                self.0.insert(b_root, (a_root, a_root_to_b_root));
            } else {
                let b_root_to_a_root = -a_root_to_b_root;
                self.0.insert(a_root, (b_root, b_root_to_a_root));
            }
            true
        }
    }

    struct Between {
        left: Name,
        middle: Name,
        right: Name,
    }

    let mut parent_map = ParentMap(Default::default());
    let mut betweens = Vec::<Between>::new();

    // Add fake node at (0, 0) so that absolute coordinates and relative differences
    // can be treated the same way
    const ORIGIN: Name = "0";

    let descriptions = input.lines().map(|l| sscanf!(l, "{Description}").unwrap());

    for Description { name, location } in descriptions {
        match location {
            LocationDescription::At(x, y) => {
                // 0 --delta-> name
                parent_map.join(ORIGIN, name, p2(x, y));
            }
            LocationDescription::Relative { target, dx, dy } => {
                // name = target + delta
                // <=> target --delta-> name
                parent_map.join(target, name, p2(dx, dy));
            }
            LocationDescription::Between(left, right) => {
                betweens.push(Between {
                    left,
                    middle: name,
                    right,
                });
            }
        }
    }

    let mut side_roots = HashMap::<(Name, Name), (Name, PointI)>::new();
    let mut middle_roots = HashMap::<(Name, Name), (Name, PointI, PointI)>::new();

    // Add anchors for when we have the absolute position of two points
    side_roots.insert((ORIGIN, ORIGIN), (ORIGIN, p2(0, 0)));
    middle_roots.insert((ORIGIN, ORIGIN), (ORIGIN, p2(0, 0), p2(0, 0)));

    loop {
        let mut changed = false;

        for b in &betweens {
            let Between {
                left,
                middle,
                right,
            } = b;
            let (left_root, left_offset) = parent_map.get(left);
            let (middle_root, middle_offset) = parent_map.get(middle);
            let (right_root, right_offset) = parent_map.get(right);

            // Check if there is another pair where the sides are in the same respective trees
            // and join their middle points together
            let key = (left_root.min(right_root), left_root.max(right_root));
            match side_roots.entry(key) {
                Entry::Occupied(occupied_entry) => {
                    let (other, other_offset) = *occupied_entry.get();
                    let combined_offset = (left_offset + right_offset - other_offset) / 2;
                    changed = parent_map.join(other, middle, combined_offset) || changed;
                }
                Entry::Vacant(vacant_entry) => {
                    vacant_entry.insert((middle, left_offset + right_offset));
                }
            }

            // Same for joining left based on middle+right and vice-versa
            for (x_root, x_offset, y) in [
                (left_root, left_offset, right),
                (right_root, right_offset, left),
            ] {
                match middle_roots.entry((middle_root, x_root)) {
                    Entry::Occupied(occupied_entry) => {
                        let (other_y, other_middle_offset, other_x_offset) = *occupied_entry.get();
                        let delta_middle = middle_offset - other_middle_offset;
                        let delta_x = x_offset - other_x_offset;
                        let value = 2 * delta_middle - delta_x;
                        changed = parent_map.join(other_y, y, value) || changed;
                    }
                    Entry::Vacant(vacant_entry) => {
                        vacant_entry.insert((y, middle_offset, x_offset));
                    }
                }
            }
        }

        if !changed {
            break;
        }
    }

    let (result_root, result) = parent_map.get("X");
    assert_eq!(result_root, ORIGIN);
    result!("{},{}", result.x, result.y);
}
