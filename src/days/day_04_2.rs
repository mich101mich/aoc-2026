#[allow(unused_imports)]
use crate::utils::*;

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_04.txt");
    // let input = "";

    let code = input.bytes().filter(|b| *b != b'\n').to_vec();
    for len in 1..code.len() {
        let is_valid = (0..len).all(|offset| {
            let mut colors = (0..)
                .map_while(|i| code.get(i * len + offset))
                .copied()
                .filter(|c| *c != b'?');

            let Some(c) = colors.next() else {
                // all '?' => we can choose any, so the offset is valid
                return true;
            };
            colors.all(|next| next == c)
        });
        if is_valid {
            result!(len);
            return;
        }
    }
}
