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
            self.inv_run(self.instructions.len() - 1, BTreeSet::from([2026])),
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

    fn inv_run(&self, step: usize, y: BTreeSet<isize>) -> usize {
        let inst = self.instructions[step];
        let mut x = BTreeSet::new();
        for y in y.into_iter() {
            x.extend(inst.inv(y));
        }
        if step == 0 {
            // println!("{x:?}");
            return x.len();
        }
        self.inv_run(step - 1, x)
    }
}

#[cfg(test)]
mod sprawling_warehouse {
    use super::*;

    const SAMPLE: &str = include_str!("../examples/day11.txt");
    const PUZZLE: &str = include_str!("../puzzles/day11.txt");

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
}
