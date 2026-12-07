#[allow(unused_imports)]
use crate::utils::*;

type Name = &'static str;

#[derive(FromScanf)]
#[sscanf("{name} is {location}")]
struct Description {
    name: &'static str,
    location: LocationDescription,
}

#[derive(FromScanf)]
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

    let mut known = HashMap::<Name, PointI>::new();
    let mut outgoing = HashMap::<Name, Vec<Name>>::new();
    let mut num_incoming = HashMap::<Name, usize>::new();

    let locations = input
        .lines()
        .map(|l| sscanf!(l, "{Description}").unwrap())
        .map(|d| (d.name, d.location))
        .to_map();

    let mut queue = VecDeque::new();
    for (&name, location) in &locations {
        match location {
            LocationDescription::At(_, _) => {
                queue.push_back(name);
            }
            LocationDescription::Relative { target, .. } => {
                outgoing.entry(target).or_default().push(name);
                num_incoming.insert(name, 1);
            }
            LocationDescription::Between(a, b) => {
                outgoing.entry(a).or_default().push(name);
                outgoing.entry(b).or_default().push(name);
                num_incoming.insert(name, 2);
            }
        }
    }

    while let Some(name) = queue.pop_front() {
        let pos = match locations[name] {
            LocationDescription::At(x, y) => p2(x, y),
            LocationDescription::Relative { target, dx, dy } => known[target] + p2(dx, dy),
            LocationDescription::Between(a, b) => (known[a] + known[b]) / 2,
        };
        known.insert(name, pos);
        if let Some(others) = outgoing.get(name) {
            for other in others {
                let Some(remaining) = num_incoming.get_mut(other) else {
                    continue;
                };
                *remaining -= 1;
                if *remaining == 0 {
                    queue.push_back(*other);
                }
            }
        }
    }

    let target = known["SHOVEL"];
    result!(format!("{},{}", target.x, target.y));
}
