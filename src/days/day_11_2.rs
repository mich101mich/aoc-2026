#[allow(unused_imports)]
use crate::utils::*;

use std::rc::Rc;

#[derive(Debug, FromScanf)]
enum BaseInstruction {
    #[sscanf("acc {op} {rhs}")]
    Left { op: Op, rhs: i64 },
    #[sscanf("{lhs} {op} acc")]
    Right { lhs: i64, op: Op },
}

impl BaseInstruction {
    fn apply_inverse(&self, node: &mut Node) {
        match self {
            BaseInstruction::Left { op, rhs } => {
                let shift = if matches!(op, Op::Add) { *rhs } else { -*rhs };
                // given `next_acc = prev_acc + shift`, where node is next_acc
                // prev_acc = next_acc - shift
                node.apply_shift(-shift);
            }
            BaseInstruction::Right { lhs, op } => {
                if matches!(op, Op::Add) {
                    node.apply_shift(-*lhs);
                } else {
                    // given `next_acc = lhs - prev_acc`, where node is next_acc
                    // prev_acc = lhs - next_acc
                    node.shift_negate(*lhs);
                }
            }
        }
    }
}

#[derive(Debug, FromScanf)]
enum Instruction {
    #[sscanf("{}")]
    Plain(BaseInstruction),
    #[sscanf("{base} if acc {cond_rel} {cond_rhs}")]
    Conditional {
        base: BaseInstruction,
        cond_rel: Comp,
        cond_rhs: i64,
    },
}

#[derive(Debug, Clone)]
enum Node {
    One(i64),
    Fork {
        a: Rc<Node>,
        b: Rc<Node>,

        /// Number of nodes in the entire tree
        count: usize,

        /// smallest value across left and right
        lower_bound: i64,
        /// biggest value across left and right
        upper_bound: i64,
        /// combined additions/subtractions that need to be applied to the subtrees
        pending_shift: i64,
        /// subtrees need to be negated
        pending_negate: bool,
    },
}

impl Node {
    /// Combines two subtrees into one Node
    fn join(a: Self, b: Self) -> Self {
        let count = a.num_numbers() + b.num_numbers();
        let lower_bound = a.lower_bound().min(b.lower_bound());
        let upper_bound = a.upper_bound().max(b.upper_bound());
        Self::Fork {
            a: Rc::new(a),
            b: Rc::new(b),
            count,
            lower_bound,
            upper_bound,
            pending_shift: 0,
            pending_negate: false,
        }
    }

    fn try_join(a: Option<Self>, b: Option<Self>) -> Option<Self> {
        match (a, b) {
            (None, x) | (x, None) => x,
            (Some(a), Some(b)) => Some(Self::join(a, b)),
        }
    }

    fn num_numbers(&self) -> usize {
        match self {
            Node::One(_) => 1,
            Node::Fork { count, .. } => *count,
        }
    }

    fn lower_bound(&self) -> i64 {
        match self {
            Node::One(x) => *x,
            Node::Fork { lower_bound, .. } => *lower_bound,
        }
    }
    fn upper_bound(&self) -> i64 {
        match self {
            Node::One(x) => *x,
            Node::Fork { upper_bound, .. } => *upper_bound,
        }
    }

    /// A value is added or subtracted from the node
    fn apply_shift(&mut self, shift: i64) {
        match self {
            Node::One(x) => *x += shift,
            Node::Fork {
                lower_bound,
                upper_bound,
                pending_shift,
                ..
            } => {
                *lower_bound += shift;
                *upper_bound += shift;
                *pending_shift += shift;
            }
        }
    }

    /// The operation `x - acc` occurred, so we need to negate the node
    fn shift_negate(&mut self, x: i64) {
        match self {
            Node::One(v) => *v = x - *v,
            Node::Fork {
                lower_bound,
                upper_bound,
                pending_shift,
                pending_negate,
                ..
            } => {
                if *pending_negate {
                    // prev: real_tree = pending_shift - tree
                    // next: real_tree = x - (pending_shift - tree)
                    //                 = x - pending_shift + tree
                    //                 = tree + (x - pending_shift)
                } else {
                    // prev: real_tree = tree + pending_shift
                    // next: real_tree = x - (tree + pending_shift)
                    //                 = x - tree - pending_shift
                    //                 = (x - pending_shift) - tree
                }
                *pending_shift = x - *pending_shift;
                *pending_negate = !*pending_negate;

                // prev: lower <= trees <= upper
                // with tree = x - tree
                // next: x - upper <= x - trees <= x - lower
                let new_lower = x - *upper_bound;
                let new_upper = x - *lower_bound;
                *lower_bound = new_lower;
                *upper_bound = new_upper;
            }
        }
    }

    /// Forks the tree at a cutoff point, returning (subtree <= cutoff, subtree > cutoff)
    fn fork_greater_than(self, cutoff: i64) -> (Option<Node>, Option<Node>) {
        if self.upper_bound() <= cutoff {
            return (Some(self), None);
        } else if self.lower_bound() > cutoff {
            return (None, Some(self));
        }

        let Self::Fork {
            a,
            b,
            pending_shift,
            pending_negate,
            ..
        } = self
        else {
            unreachable!("A single value would be caught above")
        };

        let mut a = Rc::unwrap_or_clone(a);
        let mut b = Rc::unwrap_or_clone(b);

        if pending_negate {
            a.shift_negate(0);
            b.shift_negate(0);
        }

        if pending_shift != 0 {
            a.apply_shift(pending_shift);
            b.apply_shift(pending_shift);
        }

        let (al, ar) = a.fork_greater_than(cutoff);
        let (bl, br) = b.fork_greater_than(cutoff);

        let left = Self::try_join(al, bl);
        let right = Self::try_join(ar, br);
        (left, right)
    }
}

pub fn run() {
    #[allow(unused_variables)]
    let input = include_str!("../../input/day_11.txt");
    //     let input = "acc = acc + 48 if acc < 460
    // acc = 1538 - acc
    // acc = 2109 - acc if acc > 1055
    // acc = acc + 513
    // acc = acc + -8 if acc > 1554
    // acc = 3937 - acc
    // acc = 4773 - acc if acc > 2385
    // acc = acc + 1 if acc > 2380
    // acc = 4765 - acc if acc < 2382
    // acc = acc + -1 if acc < 2384
    // acc = 4769 - acc if acc < 2385
    // acc = acc + -359";

    let instructions = input
        .lines()
        .map(|l| sscanf!(l, "acc = {Instruction}").unwrap())
        .to_vec();

    let mut root = Node::One(2026);

    // assertion 1 (tested on the last 100 instructions):
    //     All acc values (past and future) will be unique

    for instr in instructions.into_iter().rev() {
        // println!("{root:?}");
        pv!(root.num_numbers(), instr);
        match instr {
            Instruction::Plain(base) => base.apply_inverse(&mut root),
            Instruction::Conditional {
                base,
                cond_rel,
                cond_rhs,
            } => {
                // This point is a potential fork:
                // Given a line like
                //     acc = acc +- shift if acc > cutoff
                //
                // Then the forward direction would modify the values like this:
                // - All acc greater than cutoff are shifted
                // - All acc less than or equal to cutoff are kept as-is
                //
                // So, for our backwards evaluation, this means:
                // - Any next_acc less than or equal to cutoff could be a "kept as-is" value
                // - Any next_acc for which the inverted shift gives a value greater than the cutoff could be from a shifted value
                // - If next_acc is greater than cutoff, then it must have been from a shifted value
                // - If the inverted shift gives a value less than or equal to the cutoff, then it must have been "kept as-is"

                let mut new_nodes = vec![];

                if matches!(cond_rel, Comp::Gt) {
                    // if acc > cutoff
                    let cutoff = cond_rhs;
                    let (left, _) = root.clone().fork_greater_than(cutoff);

                    // left side could be from the "kept as-is" case
                    new_nodes.extend(left);

                    // Take the values that were greater before the shift
                    base.apply_inverse(&mut root);
                    let (_, right) = root.fork_greater_than(cutoff);
                    new_nodes.extend(right);
                } else {
                    // if acc < cutoff  <=>  !(acc >= cutoff)  <=>  !(acc > cutoff - 1)
                    let cutoff = cond_rhs - 1;
                    // adjusted logic:
                    // In forward direction:
                    // - If the previous value was >= cutoff, it is kept as-is

                    let (_, right) = root.clone().fork_greater_than(cutoff);

                    // right side could be from the "kept as-is" case
                    new_nodes.extend(right);

                    // Take the values that were not greater before the shift
                    base.apply_inverse(&mut root);
                    let (left, _) = root.fork_greater_than(cutoff);
                    new_nodes.extend(left);
                }

                // println!("{new_nodes:#?}");

                root = new_nodes.into_iter().reduce(Node::join).unwrap();
            }
        }
    }

    let result = root.num_numbers();
    result!(result);
}
