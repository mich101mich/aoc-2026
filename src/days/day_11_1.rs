#[allow(unused_imports)]
use crate::utils::*;

#[derive(Debug, FromScanf)]
enum Value {
    #[sscanf("acc")]
    Acc,
    #[sscanf("{}")]
    Direct(i64),
}

impl Value {
    fn resolve(&self, acc: i64) -> i64 {
        match self {
            Value::Acc => acc,
            Value::Direct(x) => *x,
        }
    }
}

#[derive(Debug, FromScanf)]
enum Instruction {
    #[sscanf("{a} {op} {b}")]
    Plain { a: Value, op: Op, b: Value },
    #[sscanf("{a} {op} {b} if acc {cond_rel} {cond_value}")]
    Conditional {
        a: Value,
        op: Op,
        b: Value,
        cond_rel: Comp,
        cond_value: Value,
    },
}

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_11.txt");
    // let input = "";

    // let mut grid = _grid(input);

    let instructions = input
        .lines()
        .map(|l| sscanf!(l, "acc = {Instruction}").unwrap())
        .to_vec();

    let mut acc = 2026;

    for instr in instructions {
        match instr {
            Instruction::Plain { a, op, b } => acc = op.apply(a.resolve(acc), b.resolve(acc)),
            Instruction::Conditional {
                a,
                op,
                b,
                cond_rel,
                cond_value,
            } => {
                if cond_rel.apply(acc, cond_value.resolve(acc)) {
                    acc = op.apply(a.resolve(acc), b.resolve(acc))
                }
            }
        }
    }

    result!(acc);
}
