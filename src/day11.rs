use std::{collections::BTreeSet, fmt::Display};

use crate::Solver;

#[derive(Copy, Clone)]
struct Condition {
    ordering: std::cmp::Ordering,
    threshold: isize,
}

#[derive(Copy, Clone)]
struct Instruction {
    m: isize,
    b: isize,
    condition: Option<Condition>,
}

impl Instruction {
    fn fwd(&self, x: isize) -> isize {
        if let Some(condition) = self.condition {
            let actual_order = x.cmp(&condition.threshold);
            if actual_order == condition.ordering {
                self.m * x + self.b
            } else {
                x
            }
        } else {
            self.m * x + self.b
        }
    }

    fn inv(&self, y: isize) -> Vec<isize> {
        let mut solutions = Vec::with_capacity(2);
        let x = (y - self.b) * self.m;

        if self.fwd(x) == y {
            solutions.push(x);
        }
        if self.fwd(y) == y {
            solutions.push(y);
        }
        solutions
    }

    // I really needed some extra help with this one. My algorithm was basically
    // correct, but modeling the ranges and getting the tricky edge cases just
    // right was rough.
    fn inv_range(&self, y: Range) -> Vec<Range> {
        let Range(y1, y2) = y;
        let x = Range::new((y1 - self.b) * self.m, (y2 - self.b) * self.m);

        let Some(Condition {
            ordering,
            threshold,
        }) = self.condition
        else {
            return vec![x];
        };

        let (shift, noop) = match ordering {
            // Branch when x was less than the threshold.
            std::cmp::Ordering::Less => (
                Range::new(isize::MIN, threshold - 1),
                Range::new(threshold, isize::MAX),
            ),
            // Branch when x was greater than the threshold.
            std::cmp::Ordering::Greater => (
                Range::new(threshold + 1, isize::MAX),
                Range::new(isize::MIN, threshold),
            ),
            std::cmp::Ordering::Equal => unreachable!(),
        };

        let mut solution = Vec::with_capacity(2);
        if let Some(x1) = Range::intersection(&x, &shift) {
            solution.push(x1);
        }
        if let Some(x2) = Range::intersection(&y, &noop) {
            solution.push(x2);
        }

        solution
    }

    // fn inv_range(&self, y: Range) -> Vec<Range> {
    //     let Range(y1, y2) = y;
    //     let mut solutions = Vec::new();
    //     let x1 = (y1 - self.b) * self.m;
    //     let x2 = (y2 - self.b) * self.m;

    //     // Easy case: the entire range shifts together.
    //     if self.fwd(x1) == y1 && self.fwd(x2) == y2 {
    //         solutions.push(Range::new(x1, x2));
    //     }
    //     // Another easy case: the entire range is no-op.
    //     if self.fwd(y1) == y1 && self.fwd(y2) == y2 {
    //         solutions.push(Range::new(y1, y2));
    //     }
    //     // Now the hard case. Some of our range hits the branching condition, but some does not.
    //     // We can tell this is going to happen if the input range, y, contains the condition.
    //     if let Some(condition) = self.condition
    //         && let y3 = condition.threshold
    //         && Range::new(x1, x2).contains(y3)
    //     {
    //         // The left side of the range will shift and the right will stay put if
    //         // we have a "<" operator.
    //         if condition.ordering == std::cmp::Ordering::Less {
    //             let x3 = ((y3 - 1) - self.b) * self.m;
    //             solutions.push(Range::new(x1, x3));
    //             solutions.push(Range::new(y3, y2));
    //         } else {
    //             // And it's the right side that shifts and left side that stays put when
    //             // we have a ">" operator.
    //             let x3 = ((y3 + 1) - self.b) * self.m;
    //             solutions.push(Range::new(x3, x2));
    //             solutions.push(Range::new(y1, y3));
    //         };
    //     }

    //     solutions
    // }
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.m == -1 {
            write!(f, "acc = {} - acc", self.b)?;
        } else {
            let sign = if self.b > 0 { "+" } else { "-" };
            write!(f, "acc = acc {} {}", sign, self.b.abs())?;
        }
        if let Some(condition) = self.condition {
            let comparison = if condition.ordering == std::cmp::Ordering::Greater {
                ">"
            } else {
                "<"
            };
            write!(f, " if acc {} {}", comparison, condition.threshold)?;
        }

        Ok(())
    }
}

pub struct Puzzle {
    instructions: Vec<Instruction>,
}

impl Solver<isize, usize> for Puzzle {
    fn new(input: &str) -> Self {
        let mut instructions = Vec::new();
        for line in input.trim().lines() {
            let tokens: Vec<_> = line.split_ascii_whitespace().collect();
            if !(tokens.len() == 5 || tokens.len() == 9) {
                panic!("unexpected length {tokens:?}");
            }
            let sign = match tokens[3] {
                "+" => 1,
                "-" => -1,
                _ => panic!("unexpected sign"),
            };
            let (m, b) = if tokens[2] == "acc" {
                (1, sign * tokens[4].parse::<isize>().expect("right change"))
            } else {
                (sign, tokens[2].parse().expect("left change"))
            };
            let condition = match tokens.len() {
                5 => None,
                9 => Some(Condition {
                    ordering: match tokens[7] {
                        ">" => std::cmp::Ordering::Greater,
                        "<" => std::cmp::Ordering::Less,
                        _ => panic!("unexpected comparison operator {}", tokens[7]),
                    },
                    threshold: tokens[8].parse().expect("condition amount"),
                }),
                _ => unreachable!(),
            };
            instructions.push(Instruction { m, b, condition })
        }
        Self { instructions }
    }

    fn solve(&self) -> (isize, usize) {
        (
            self.run(2026),
            // self.inv_run(self.instructions.len() - 1, BTreeSet::from([2026])),
            self.inv_range_run(self.instructions.len() - 1, Vec::from([Range(2026, 2026)])),
        )
    }
}

impl Puzzle {
    fn run(&self, item: isize) -> isize {
        let mut acc = item;
        for instruction in self.instructions.iter() {
            let y = instruction.fwd(acc);
            // println!(
            //     "{:<51}: {} -> {}{}",
            //     instruction.to_string(),
            //     acc,
            //     y,
            //     if acc == y { " (no-op)" } else { "" }
            // );
            assert!(instruction.inv(y).contains(&acc));
            acc = y;
        }
        acc
    }

    // fn inv_run(&self, step: usize, y: BTreeSet<isize>) -> usize {
    //     let inst = self.instructions[step];
    //     let mut x = BTreeSet::new();
    //     for y in y.into_iter() {
    //         x.extend(inst.inv(y));
    //     }
    //     if step == 0 {
    //         // println!("{x:?}");
    //         return x.len();
    //     }
    //     self.inv_run(step - 1, x)
    // }

    fn inv_range_run(&self, step: usize, y: Vec<Range>) -> usize {
        let inst = self.instructions[step];
        let mut x = Vec::new();
        for y in y.into_iter() {
            x.extend(inst.inv_range(y));
        }
        x.sort();
        let mut x_merged = Vec::new();
        for r1 in x.into_iter() {
            if let Some(r2) = x_merged.pop() {
                if let Some(merged) = Range::union(&r1, &r2) {
                    x_merged.push(merged);
                } else {
                    x_merged.push(r2);
                    x_merged.push(r1);
                }
            } else {
                x_merged.push(r1);
            }
        }
        if step == 0 {
            // println!("{x_merged:?}");
            return x_merged.iter().map(Range::length).sum();
        }
        self.inv_range_run(step - 1, x_merged)
    }
}

#[derive(Clone, Copy, Eq, PartialEq, Debug, PartialOrd, Ord)]
struct Range(isize, isize);

impl Range {
    fn new(a: isize, b: isize) -> Self {
        Self(a.min(b), a.max(b))
    }

    fn union(r1: &Self, r2: &Self) -> Option<Self> {
        let (left, right) = if r1.0 <= r2.0 { (r1, r2) } else { (r2, r1) };
        if left == right {
            Some(*left)
        } else if left.0 == right.0 {
            Some(Self(left.0, left.1.max(right.1)))
        } else if left.1 == right.1 {
            Some(Self(left.0, left.1))
        } else if right.1 <= left.1 {
            Some(*left)
        } else if left.1 + 1 >= right.0 {
            Some(Self(left.0, right.1))
        } else {
            None
        }
    }

    fn intersection(r1: &Self, r2: &Self) -> Option<Self> {
        let start = r1.0.max(r2.0);
        let end = r1.1.min(r2.1);
        if start <= end {
            Some(Self(start, end))
        } else {
            None
        }
    }

    fn contains(&self, item: isize) -> bool {
        self.0 <= item && item <= self.1
    }

    fn length(&self) -> usize {
        self.0.abs_diff(self.1) + 1
    }
}

#[cfg(test)]
mod sprawling_warehouse {
    use super::*;

    const SAMPLE: &str = include_str!("../examples/day11.txt");
    // const PUZZLE: &str = include_str!("../puzzles/day11.txt");

    #[test]
    fn test1() {
        assert_eq!(Puzzle::new(SAMPLE).solve(), (3545, 40))
    }

    #[test]
    fn test_fwd() {
        for location_id in [
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
            455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
            496, 497, 498, 503, 504, 507,
        ] {
            println!("== {location_id} ==");
            assert_eq!(Puzzle::new(SAMPLE).run(location_id), 2026);
            println!();
        }
    }

    #[test]
    fn test_ranges() {
        for (r1, r2, expect) in [
            (Range(0, 10), Range(0, 10), Some(Range(0, 10))), // same range
            (Range(0, 10), Range(3, 9), Some(Range(0, 10))),  // one is inside other
            (Range(0, 10), Range(11, 20), Some(Range(0, 20))), // adjacent
            (Range(0, 10), Range(5, 15), Some(Range(0, 15))), // partial overlap
            (Range(0, 10), Range(12, 20), None),              // disjoint
            (Range(1, 1), Range(2, 2), Some(Range(1, 2))),    // adjacent unit ranges
            (Range(1, 1), Range(3, 3), None),                 // disjoint unit ranges
        ] {
            assert_eq!(Range::union(&r1, &r2), expect);
            assert_eq!(Range::union(&r2, &r1), expect);
        }
    }
}
