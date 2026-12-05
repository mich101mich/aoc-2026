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

#[derive(Debug, Clone, Copy, Default)]
struct Digits([u8; 4]);

impl Digits {
    fn try_from_number(n: usize) -> Option<Self> {
        if n > 9999 {
            return None;
        }
        Some(Self([n / 1000, n / 100, n / 10, n].map(|x| (x % 10) as u8)))
    }
    fn try_from_str(s: &str) -> Option<Self> {
        if s.len() > 4 {
            return None;
        }
        let digits = s.bytes().map(|b| b - b'0');
        let mut ret = Self::default();
        for (a, b) in ret.0.iter_mut().skip(4 - s.len()).zip(digits) {
            *a = b
        }
        Some(ret)
    }
    fn to_number(self) -> usize {
        self.0[0] as usize * 1000
            + self.0[1] as usize * 100
            + self.0[2] as usize * 10
            + self.0[3] as usize
    }
    fn try_push(&self, digit: u8) -> Option<Self> {
        if self.0[0] != 0 {
            return None;
        }
        Some(Self([self.0[1], self.0[2], self.0[3], digit]))
    }
    fn pop(&self) -> Self {
        Self([0, self.0[0], self.0[1], self.0[2]])
    }
    fn replace(&self, a: u8, b: u8) -> Self {
        let Some(start) = self.0.iter().position(|d| *d != 0) else {
            // all 0, might replace last if necessary
            let last_digit = if a == 0 { b } else { 0 };
            return Self([0, 0, 0, last_digit]);
        };
        let mut ret = *self;
        for c in ret.0.iter_mut().skip(start) {
            if *c == a {
                *c = b;
            }
        }
        ret
    }
}

impl Button {
    fn apply(&self, s: Digits) -> Option<Digits> {
        match self {
            Button::Append(x) => s.try_push(*x),
            Button::Multiply(x) => Digits::try_from_number(s.to_number() * x),
            Button::Divide(x) => Digits::try_from_number(s.to_number() / x),
            Button::Replace(a, b) => Some(s.replace(*a, *b)),
            Button::Octal => Digits::try_from_str(&format!("{:o}", s.to_number())),
            Button::Backspace => Some(s.pop()),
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

    let mut reachable = HashSet::new();
    reachable.insert(0);
    let mut queue = vec![Digits::default()];
    while let Some(s) = queue.pop() {
        for op in &buttons {
            if let Some(out) = op.apply(s)
                && reachable.insert(out.to_number())
            {
                queue.push(out);
            }
        }
    }

    let result = reachable.iter().sum::<usize>();
    result!(result);
}
