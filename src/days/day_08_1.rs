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

    let mut password = seed.as_bytes().to_vec();
    for step in 0.. {
        let end = password.len();
        password.extend_from_within(step..step + step + 1);
        password[end..].reverse();

        if password.len() >= start + target_length {
            break;
        }
    }
    let password = str::from_utf8(&password[start - 1..start - 1 + target_length]).unwrap();
    result!(password);
}
