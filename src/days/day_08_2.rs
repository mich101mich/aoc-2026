#[allow(unused_imports)]
use crate::utils::*;

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_08.txt");
    //     let input = "Seed: abcde
    // Password start: 60
    // Password length: 8";

    let mut lines = input.lines();
    let seed = sscanf!(lines.next().unwrap(), "Seed: {&str}").unwrap();
    let start = sscanf!(lines.next().unwrap(), "Password start: {usize}").unwrap();
    let target_length = sscanf!(lines.next().unwrap(), "Password length: {usize}").unwrap();

    let start = start + 100000000000000;

    let required_len = (start - 1) + target_length;

    struct Segment {
        step: usize,
        len: usize,
        new_len: usize,
    }
    let mut segments = Vec::<Segment>::new();

    let mut len = seed.len();
    for step in 0.. {
        // taking (step+1) chars and appending them to the end
        let new_len = len + (step + 1);
        segments.push(Segment { step, len, new_len });
        if new_len > required_len {
            pv!(step, len, new_len);
            break;
        }
        len = new_len;
    }

    fn char_at(mut i: usize, seed: &[u8], segments: &[Segment]) -> u8 {
        for Segment { step, len, new_len } in segments.iter().rev() {
            if i < *len {
                continue;
            }

            // step `step` took the chars at step..(step+step+1) and appended them in reverse order.
            // 0 .. step .. se ..  len  .. i ..  new_len
            //        |      \_____/               |
            //         \___________________________/
            let offset_rev = new_len - 1 - i;
            i = step + offset_rev;
            if i < seed.len() {
                break;
            }
        }
        seed[i]
    }

    let password = ((start - 1)..(start - 1 + target_length))
        .map(|i| char_at(i, seed.as_bytes(), &segments))
        .to_vec();
    let password = str::from_utf8(&password).unwrap();

    result!(password);
}
