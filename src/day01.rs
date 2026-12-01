use std::collections::HashMap;

use crate::Solver;

pub struct Puzzle {
    ids: Vec<usize>,
}

impl Solver for Puzzle {
    fn new(input: &str) -> Self {
        Self {
            ids: input
                .trim()
                .lines()
                .map(|line| line.parse().unwrap())
                .collect(),
        }
    }

    fn solve(&self) -> (usize, usize) {
        let mut h: HashMap<usize, usize> = HashMap::new();

        for x in self.ids.iter().copied() {
            *h.entry(x).or_default() += 1;
        }

        let mut counts: Vec<_> = h.into_iter().collect();
        // Clippy says we can use sort_by_key here instead of an unnecessary sort_by.
        // counts.sort_by(|&(_, v1), &(_, v2)| v1.cmp(&v2));
        counts.sort_by_key(|&(_, v1)| v1);
        let part1 = counts.iter().rev().take(3).map(|&(k, _)| k).product();
        let part2 = counts.iter().take(3).map(|&(k, _)| k).product();

        (part1, part2)
    }
}

#[cfg(test)]
mod dusty_shed {
    use super::*;
    #[test]
    fn test() {
        assert_eq!(
            Puzzle::new(include_str!("../examples/day01.txt")).solve(),
            (186276, 193050)
        )
    }
}
