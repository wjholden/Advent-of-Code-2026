use std::collections::HashSet;

use crate::Solver;

pub struct Puzzle {
    trees: HashSet<(isize, isize)>,
}

impl Solver for Puzzle {
    fn new(input: &str) -> Self {
        let mut trees = HashSet::new();
        for (row, line) in input.trim().lines().enumerate() {
            for (col, c) in line.char_indices() {
                if c == '#' {
                    trees.insert((row as isize, col as isize));
                }
            }
        }
        Self { trees }
    }

    fn solve(&self) -> (usize, usize) {
        let mut squares = 0;
        let mut rotated = 0;

        for (r1, c1) in self.trees.iter().copied() {
            for (r2, c2) in self.trees.iter().copied() {
                let dr = r2 - r1;
                let dc = c2 - c1;
                if dr < 0 || dc <= 0 {
                    continue;
                }

                let p3 = (r2 + dc, c2 - dr);
                let p4 = (p3.0 - dr, p3.1 - dc);
                if self.trees.contains(&p3) && self.trees.contains(&p4) {
                    if dr == 0 {
                        squares += 1;
                    } else {
                        rotated += 1;
                    }
                }
            }
        }
        (squares, squares + rotated)
    }
}

#[cfg(test)]
mod foggy_forest {
    use super::*;

    #[test]
    fn part1() {
        for (input, output) in [
            (
                "#...#
.....
.....
.....
#...#
",
                1,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#
",
                1,
            ),
            (
                "#.#.#
.....
#.#.#
.....
#.#.#
",
                5,
            ),
            (
                "#####
#####
#####
#####
#####
",
                30,
            ),
        ] {
            let p = Puzzle::new(input);
            assert_eq!(p.solve().0, output);
        }
    }

    #[test]
    fn part2() {
        for (input, output) in [
            (
                "#...#
.....
.....
.....
#...#",
                1,
            ),
            (
                ".#...
....#
.....
#....
...#.",
                1,
            ),
            (
                "..#..
.....
#...#
.....
..#..
",
                1,
            ),
            (
                "#.###
.##.#
##.##
.#.#.
.##.#",
                5,
            ),
            (
                "#######
#######
#######
#######
#######
#######
#######",
                196,
            ),
        ] {
            let p = Puzzle::new(input);
            assert_eq!(p.solve().1, output);
        }
    }
}
