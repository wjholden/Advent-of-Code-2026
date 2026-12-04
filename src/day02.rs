use std::{array, collections::HashMap};

use crate::Solver;

pub struct Puzzle(String);

impl Solver for Puzzle {
    fn new(input: &str) -> Self {
        Self(input.trim().to_owned())
    }

    fn solve(&self) -> (usize, usize) {
        (self.part1(), self.part2())
    }
}

impl Puzzle {
    fn part1(&self) -> usize {
        let mut it = "roygbv".chars().cycle().skip(1);
        let mut part1 = 0;
        for c in self.0.chars() {
            while let Some(waypoint) = it.next()
                && waypoint != c
            {
                part1 += 1;
            }
            part1 += 1;
        }
        part1
    }

    fn part2(&self) -> usize {
        let mut strategy = HashMap::new();

        // Plan the optimal move for each input letter.
        for (i, c) in "roygbv".chars().enumerate() {
            let best: [char; 6] = array::from_fn(|j| {
                let k = (6 + i - j) % 6;
                "roygbv".as_bytes()[k] as char
            });
            strategy.insert(c, best);
        }

        // Could probably improve this by tallying up the character counts
        // instead of leaving duplicated symbols in a vector, but really this
        // algorithm is fast enough on these small inputs.
        let mut available: Vec<char> = self.0.chars().collect();
        let mut current = 'r';
        let mut new_order = vec![];
        while !available.is_empty() {
            let best = strategy[&current];
            for candidate in best {
                if available.contains(&candidate) {
                    available.swap_remove(available.iter().position(|&c| c == candidate).unwrap());
                    new_order.push(candidate);
                    current = candidate;
                    break;
                }
            }
        }

        Puzzle(new_order.iter().collect()).part1()
    }
}

#[cfg(test)]
mod fulminating_farmland {
    use super::*;

    #[test]
    fn part1() {
        for (input, output) in [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ] {
            let p = Puzzle::new(input);
            assert_eq!(p.part1(), output);
        }
    }

    #[test]
    fn part2() {
        for (input, output) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            let p = Puzzle::new(input);
            assert_eq!(p.part2(), output);
        }
    }
}
