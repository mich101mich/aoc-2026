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
    let input = include_str!("../../input/day_07.txt");
    // let input = "";

    struct ParentMap(HashMap<Name, (Name, PointI)>); // node => (parent, offset from parent)
    impl ParentMap {
        fn get(&mut self, x: Name) -> (Name, PointI) {
            let (parent, offset) = self.0.get(x).copied().unwrap_or((x, p2(0, 0)));
            if x == parent {
                return (x, offset);
            }
            let (real_parent, extra_offset) = self.get(parent);
            let total_offset = offset + extra_offset;
            *self.0.get_mut(x).unwrap() = (real_parent, total_offset);
            (real_parent, total_offset)
        }

        fn join(&mut self, a: Name, b: Name, delta: PointI) -> bool {
            let (pa, pao) = self.get(a);
            let (pb, pbo) = self.get(b);
            if pa == pb {
                return false;
            }

            //   a    --delta-->    b
            //   ^                  ^
            //  pao                pbo
            //   |                  |
            //  pa      --?-->     pb
            let offset_pb_from_pa = (pao + delta) - pbo;
            self.0.insert(pb, (pa, offset_pb_from_pa));
            true
        }
    }

    struct Between {
        left: Name,
        middle: Name,
        right: Name,
    }

    let mut parent_map = ParentMap(Default::default());
    let mut known_pos = Vec::<(Name, PointI)>::new();
    let mut betweens = Vec::<Between>::new();

    let descriptions = input.lines().map(|l| sscanf!(l, "{Description}").unwrap());

    for Description { name, location } in descriptions {
        match location {
            LocationDescription::At(x, y) => {
                // 0 --delta-> name
                known_pos.push((name, p2(x, y)));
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

    let mut map_e = HashMap::<(Name, Name), (Name, PointI)>::new();
    let mut map_m = HashMap::<(Name, Name), (Name, PointI, PointI)>::new();

    loop {
        let mut changed = false;

        // for m, a, b in B:
        for b in &betweens {
            let Between {
                left,
                middle,
                right,
            } = b;
            // (rm, om), (ra, oa), (rb, ob) = find(m), find(a), find(b)
            let (left_root, left_offset) = parent_map.get(left);
            let (middle_root, middle_offset) = parent_map.get(middle);
            let (right_root, right_offset) = parent_map.get(right);
            // k = tuple(sorted((ra, rb)))
            let key = (left_root.min(right_root), left_root.max(right_root));

            // if k in E:
            match map_e.entry(key) {
                Entry::Occupied(occupied_entry) => {
                    //     ch |= link(m, E[k][0], (oa + ob - E[k][1]) / 2)
                    let (other, other_offset) = *occupied_entry.get();
                    let combined_offset = (left_offset + right_offset - other_offset) / 2;
                    changed = parent_map.join(other, middle, combined_offset) || changed;
                }
                // else:
                Entry::Vacant(vacant_entry) => {
                    //     E[k] = m, oa + ob
                    vacant_entry.insert((middle, left_offset + right_offset));
                }
            }

            // for rx, ox, y in (ra, oa, b), (rb, ob, a):
            for (rx, ox, y) in [
                (left_root, left_offset, right),
                (right_root, right_offset, left),
            ] {
                //     if (rm, rx) in M:
                match map_m.entry((middle_root, rx)) {
                    Entry::Occupied(occupied_entry) => {
                        //         y2, om2, ox2 = M[rm, rx]
                        let (y2, om2, ox2) = *occupied_entry.get();
                        //         ch |= link(y, y2, 2 * (om - om2) - (ox - ox2))
                        let value = 2 * (middle_offset - om2) - (ox - ox2);
                        changed = parent_map.join(y2, y, value) || changed;
                    }
                    //     else:
                    Entry::Vacant(vacant_entry) => {
                        //         M[rm, rx] = y, om, ox
                        vacant_entry.insert((y, middle_offset, ox));
                    }
                }
            }
        }

        if !changed {
            break;
        }
    }

    let mut root_positions = HashMap::<Name, PointI>::new();
    for (x, pos) in known_pos {
        let (root, offset) = parent_map.get(x);
        let root_pos = pos - offset;
        match root_positions.entry(root) {
            Entry::Occupied(occupied_entry) => assert_eq!(*occupied_entry.get(), root_pos),
            Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(root_pos);
            }
        }
    }

    fn get_pos(
        root_positions: &HashMap<Name, cgmath::Vector2<isize>>,
        parent_map: &mut ParentMap,
        x: Name,
    ) -> Option<PointI> {
        let (root, offset) = parent_map.get(x);
        root_positions.get(root).map(|p| p + offset)
    }

    // ch = True
    // while ch:  # propagate: a between line with two points known gives the third
    loop {
        //     ch = False
        let mut changed = false;
        //     for m, a, b in B:
        for Between {
            left: a,
            middle: m,
            right: b,
        } in &betweens
        {
            //         for x, p, q, f in (m, a, b, lambda p, q: (p + q) / 2), (a, m, b, lambda p, q: 2 * p - q), (b, m, a, lambda p, q: 2 * p - q):
            type Lambda = fn(PointI, PointI) -> PointI;
            let entries: [(_, _, _, Lambda); 3] = [
                (m, a, b, |p, q| (p + q) / 2),
                (a, m, b, |p, q| 2 * p - q),
                (b, m, a, |p, q| 2 * p - q),
            ];
            for (x, p, q, f) in entries {
                let pos_x = get_pos(&root_positions, &mut parent_map, x);
                let pos_p = get_pos(&root_positions, &mut parent_map, p);
                let pos_q = get_pos(&root_positions, &mut parent_map, q);
                //             if pos(x) is None and pos(p) is not None and pos(q) is not None:
                let (None, Some(pos_p), Some(pos_q)) = (pos_x, pos_p, pos_q) else {
                    continue;
                };
                //                 r, o = find(x)
                let (x_root, x_offset) = parent_map.get(x);
                //                 known[r] = f(pos(p), pos(q)) - o
                root_positions.insert(x_root, f(pos_p, pos_q) - x_offset);
                //                 ch = True
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    let result = get_pos(&root_positions, &mut parent_map, "X").unwrap();
    result!("{},{}", result.x, result.y);
}
