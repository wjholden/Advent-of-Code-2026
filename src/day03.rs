use std::{
    cmp::{max, min},
    collections::HashSet,
};

use crate::Solver;

pub struct Puzzle {
    trees: HashSet<(usize, usize)>,
    rows: usize,
    cols: usize,
}

impl Solver for Puzzle {
    fn new(input: &str) -> Self {
        let mut trees = HashSet::new();
        let mut rows = 0;
        let mut cols = 0;
        for (row, line) in input.trim().lines().enumerate() {
            for (col, c) in line.char_indices() {
                if c == '#' {
                    trees.insert((row, col));
                }
                cols = cols.max(col + 1);
            }
            rows = rows.max(row + 1);
        }
        Self { trees, rows, cols }
    }

    fn solve(&self) -> (usize, usize) {
        (self.part1(), self.part2())
    }
}

impl Puzzle {
    fn part1(&self) -> usize {
        let mut squares = 0;
        for (row, col) in self.trees.iter().copied() {
            let max_length = min(self.rows - row, self.cols - col);
            for length in 1..max_length {
                if self.trees.contains(&(row + length, col))
                    && self.trees.contains(&(row, col + length))
                    && self.trees.contains(&(row + length, col + length))
                {
                    squares += 1;
                }
            }
        }
        squares
    }

    // fn part2(&self) -> usize {
    //     let mut squares = 0;
    //     for (row, col) in self.trees.iter().copied() {
    //         let max_length = min(self.rows - row, self.cols - col);
    //         for length in 1..max_length {
    //             for shift in 0..=length {
    //                 let p1 = (row + length - shift, col.wrapping_sub(shift));
    //                 let p2 = (
    //                     row + length + shift - 1,
    //                     ((col + length) - shift).wrapping_sub(1),
    //                 );
    //                 let p3 = (row + shift, col + length - shift);
    //                 print!(
    //                     "For length {length} and shift {shift}: does {:?} form a square with {p1:?}, {p2:?}, and {p3:?}?",
    //                     (row, col)
    //                 );
    //                 if self.trees.contains(&p1)
    //                     && self.trees.contains(&p2)
    //                     && self.trees.contains(&p3)
    //                 {
    //                     squares += 1;
    //                     println!(" Yes");
    //                 } else {
    //                     println!(" No");
    //                 }
    //             }
    //         }
    //     }
    //     squares
    // }

    fn part2(&self) -> usize {
        let mut squares = 0;
        // In this world, the top row is 0 and the left column is 0.
        // We begin at the top-left square.
        for (row, col) in self.trees.iter().copied() {
            let max_length = max(self.rows - row, self.cols - col);
            // let max_length = (self.rows - row) + self.cols; // same answer, but slower.
            for length in 1..max_length {
                // We are searching for a rotation of the square that has corners
                // at p1 in the top right, p2 in the bottom right, and p3 at the bottom left.
                // We use Manhattan distance for this. The total shift can be zero up to one
                // less than the length of the square. Shift means that we either add or subtract
                // that amount to the row and column.
                // For p1, we add to the row and subtract from the column.
                // For p2, we also add to the row and subtract from the column.
                // For p3, we subtract from both the row and the column.
                // Because p3 shifts left of our starting point, we could get a negative column
                // value. For this reason, we use wrapping_sub to avoid the panic in debug mode.
                for shift in 0..length {
                    let dr = shift;
                    let dc = length - shift;
                    let p1 = (row + dr, col + dc);
                    // This is so weird. You have to de-duplicate the length that you're adding to both x and y.
                    let p2 = (row + dr + dc, (col + dc).wrapping_sub(dr));
                    let p3 = (row + dc, col.wrapping_sub(dr));
                    if self.trees.contains(&p1)
                        && self.trees.contains(&p2)
                        && self.trees.contains(&p3)
                    {
                        squares += 1;
                    }
                }
            }
        }
        squares
    }
}

#[cfg(test)]
mod puzzle_name {
    use super::*;

    #[test]
    fn test1() {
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
            assert_eq!(p.part1(), output);
        }
    }

    #[test]
    fn test2() {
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
            assert_eq!(p.part2(), output);
        }
    }
}
