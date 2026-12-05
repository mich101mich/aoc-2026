#[allow(unused_imports)]
use crate::utils::*;

#[derive(Debug, FromScanf)]
enum Button {
    #[sscanf("[{}]")]
    Append(u8),
    #[sscanf("[*{}]")]
    Multiply(usize),
    #[sscanf("[/{}]")]
    Divide(usize),
    #[sscanf("[{}->{}]")]
    Replace(u8, u8),
    #[sscanf("[oct]")]
    Octal,
    #[sscanf("[bksp]")]
    Backspace,
}

#[derive(Debug)]
struct Digits(Vec<u8>);
impl Digits {
    fn push(&mut self, digit: u8) {
        self.0.push(digit);
    }
    fn to_number(&self) -> usize {
        let mut n = 0;
        for d in self.0.iter() {
            n = n * 10 + *d as usize;
        }
        n
    }
}

impl Button {
    fn apply(&self, s: &Digits, out: &mut Digits) {
        out.0.clear();
        match self {
            Button::Append(x) => {
                if s.0 != [0] {
                    out.0.extend_from_slice(&s.0);
                }
                out.push(*x);
            }
            Button::Multiply(x) => {
                let mut carry = 0;
                let mut iter = s.0.iter().rev();
                loop {
                    if let Some(c) = iter.next() {
                        carry += *c as usize * x;
                    }
                    if carry == 0 {
                        break;
                    }
                    out.push((carry % 10) as u8);
                    carry /= 10;
                }
                out.0.reverse();
            }
            Button::Divide(x) => {
                let mut carry = 0;
                for c in s.0.iter() {
                    carry = carry * 10 + *c as usize;
                    let next_digit = (carry / x) as u8;
                    carry %= x;
                    if out.0.is_empty() && next_digit == 0 {
                        // skip leading 0
                    } else {
                        out.push(next_digit);
                    }
                }
            }
            Button::Replace(a, b) => {
                for c in s.0.iter() {
                    out.push(if *c == *a { *b } else { *c });
                }
            }
            Button::Octal => {
                let mut n = s.to_number();
                while n > 0 {
                    out.push((n % 8) as u8);
                    n /= 8;
                }
                out.0.reverse();
            }
            Button::Backspace => {
                out.0.extend_from_slice(&s.0);
                out.0.pop();
            }
        }

        if out.0.is_empty() {
            out.push(0);
        }
    }
}

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_05.txt");
    // let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    let buttons = input
        .split(' ')
        .map(|l| sscanf!(l, "{Button}").unwrap())
        .to_vec();

    let s = Digits(vec![0]);

    let mut first_s = Digits(vec![]);
    let mut second_s = Digits(vec![]);
    let mut third_s = Digits(vec![]);
    let mut reachable = HashSet::new();
    reachable.insert(0);
    for first in &buttons {
        first.apply(&s, &mut first_s);
        reachable.insert(first_s.to_number());

        for second in &buttons {
            second.apply(&first_s, &mut second_s);
            reachable.insert(second_s.to_number());

            for third in &buttons {
                third.apply(&second_s, &mut third_s);
                reachable.insert(third_s.to_number());
            }
        }
    }

    let result = reachable.iter().sum::<usize>();
    result!(result);
}
