use std::{collections::HashSet, fmt::Display};

use nalgebra::DMatrix;

use crate::{Solver, day09::Inference::*};

#[derive(Clone)]
struct Mainboard(DMatrix<char>);

pub struct Puzzle(Mainboard);

impl Solver for Puzzle {
    fn new(input: &str) -> Self {
        let input = input.trim();
        let rows = input.lines().count();
        let cols = input.lines().next().unwrap().len();

        let mainboard =
            DMatrix::from_row_iterator(rows, cols, input.chars().filter(|c| !c.is_whitespace()));

        Self(Mainboard(mainboard))
    }

    fn solve(&self) -> (usize, usize) {
        let board = self.0.fill();
        let part1 = board.print_time();
        let part2 = board.repair((0, 0), (0, 1));
        (part1, part2.unwrap())
    }
}

enum Inference {
    No,
    Maybe,
    Yes,
}

impl Mainboard {
    // There must have been a better way...
    fn fill(&self) -> Self {
        let mut mainboard = self.clone();

        let mut changes = true;
        while changes == true {
            let mut change_count = 0;
            // Are we really going to have to walk every position every time?
            for row in 0..mainboard.0.nrows() {
                for col in 0..mainboard.0.ncols() {
                    // We can only attempt inference on the damaged traces.
                    if mainboard.0[(row, col)] != '.' {
                        continue;
                    }
                    let up = mainboard.0.get((row.wrapping_sub(1), col));
                    let down = mainboard.0.get((row + 1, col));
                    let left = mainboard.0.get((row, col.wrapping_sub(1)));
                    let right = mainboard.0.get((row, col + 1));

                    let top_open = match up {
                        None | Some('#' | '-' | 'L' | 'J') => No,
                        Some('.') => Maybe,
                        Some('|' | 'F' | '7') => Yes,
                        Some(c) => panic!("unexpected symbol {c}"),
                    };
                    let bottom_open = match down {
                        None | Some('#' | '-' | 'F' | '7') => No,
                        Some('.') => Maybe,
                        Some('|' | 'J' | 'L') => Yes,
                        Some(c) => panic!("unexpected symbol {c}"),
                    };
                    let left_open = match left {
                        None | Some('#' | '|' | 'J' | '7') => No,
                        Some('.') => Maybe,
                        Some('-' | 'F' | 'L') => Yes,
                        Some(c) => panic!("unexpected symbol {c}"),
                    };
                    let right_open = match right {
                        None | Some('#' | '|' | 'F' | 'L') => No,
                        Some('.') => Maybe,
                        Some('-' | 'J' | '7') => Yes,
                        Some(c) => panic!("unexpected symbol {c}"),
                    };

                    // Simple true/false matching isn't enough. We need three states.
                    let change = match (top_open, bottom_open, left_open, right_open) {
                        (No, No, No, _) | (No, No, _, No) | (No, _, No, No) | (_, No, No, No) => {
                            None
                        }
                        (Maybe, Maybe, Maybe, _)
                        | (Maybe, Maybe, _, Maybe)
                        | (Maybe, _, Maybe, Maybe)
                        | (_, Maybe, Maybe, Maybe) => None,
                        (Yes, Yes, Yes, _)
                        | (Yes, Yes, _, Yes)
                        | (Yes, _, Yes, Yes)
                        | (_, Yes, Yes, Yes) => None, // maybe?
                        (Yes, Yes, _, _) => Some('|'),
                        (Yes, _, Yes, _) => Some('J'),
                        (Yes, _, _, Yes) => Some('L'),
                        (_, Yes, Yes, _) => Some('7'),
                        (_, Yes, _, Yes) => Some('F'),
                        (_, _, Yes, Yes) => Some('-'),
                        (No, _, No, _) => Some('F'),
                        (No, _, _, No) => Some('7'),
                        (_, No, No, _) => Some('L'),
                        (_, No, _, No) => Some('J'),
                        (No, No, _, _) => Some('-'),
                        (_, _, No, No) => Some('|'),
                        (Maybe, Maybe, _, _)
                        | (Maybe, _, Maybe, _)
                        | (Maybe, _, _, Maybe)
                        | (_, Maybe, Maybe, _)
                        | (_, Maybe, _, Maybe)
                        | (_, _, Maybe, Maybe) => None,
                    };

                    if let Some(c) = change {
                        mainboard.0[(row, col)] = c;
                        change_count += 1;
                    }
                }
            }
            changes = change_count > 0;
        }

        mainboard
    }

    fn repair(&self, mut p: (usize, usize), mut d: (isize, isize)) -> Option<usize> {
        // println!("Starting at {p:?} with direction {d:?}");
        // println!("{}", self.0);

        // Follow circuit until we have to make a decision.
        loop {
            // println!("{p:?}, {d:?}");

            // Advance to next position.
            p = (p.0.wrapping_add_signed(d.0), p.1.wrapping_add_signed(d.1));

            match self.0.get(p) {
                None => return None,         // we went off the map somehow
                Some('.') => break,          // found a decision point
                Some('#') => return None, // we've run into a wall. This should have been impossible.
                Some('|') | Some('-') => (), // no change in direction.
                Some('F') | Some('J') => {
                    d = (-d.1, -d.0);
                }
                Some('L') | Some('7') => {
                    d = (d.1, d.0);
                }
                Some(other) => panic!("unexpected symbol {other}"), // all others we will update position then direction.
            }
        }

        // println!("Found a '.' at {p:?}.");

        // We have reached a '.' where we have to make a decision.
        // What are the possible moves? Let's just spam this thing naively.
        let possibilities = match d {
            (0, 1) => ['-', 'J', '7'],
            (0, -1) => ['-', 'L', 'F'],
            (1, 0) => ['|', 'L', 'J'],
            (-1, 0) => ['|', 'F', '7'],
            _ => panic!("impossible direction {d:?}"),
        };

        for decision in possibilities {
            let mut m = self.0.clone();
            m[p] = decision;
            let next_d = match decision {
                '|' | '-' => d,
                'F' | 'J' => (-d.1, -d.0),
                'L' | '7' => (d.1, d.0),
                _ => unreachable!(),
            };
            // println!("Decision: {p:?} gets {decision}");
            // println!();
            let child = Mainboard(m).fill(); // .fill()
            match child.test_circuit() {
                // Incorrect tells us that this is no longer a candidate solution
                // and there is no need to continue on this branch.
                Evaluation::Incorrect => continue,
                // Incomplete means that we _might_ be on a branch that leads to
                // the solution. This is the recursive case.
                Evaluation::Incomplete => {
                    if let solution = child.repair(p, next_d)
                        && solution.is_some()
                    {
                        return solution;
                    } else {
                        continue;
                    }
                }
                Evaluation::Complete => return Some(child.print_time()),
            }
        }

        None
    }

    fn print_time(&self) -> usize {
        let mut total = 0;
        for row in 0..self.0.nrows() {
            for col in 0..self.0.ncols() {
                let position_factor = 1 + row + col * 1000;
                let time = match self.0[(row, col)] {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => 0,
                };
                total += time * position_factor;
            }
        }
        total
    }

    /// Test if the board is a complete solution to the puzzle.
    /// This function starts at the top-left corner and follows
    /// the circuit as far as possible.
    fn test_circuit(&self) -> Evaluation {
        let mut board = self.0.clone();
        let mut position = (0usize, 0usize);
        let (mut dr, mut dc) = (0isize, 1isize);
        assert_eq!(board[position], 'F');
        let mut visited = HashSet::new();

        // Procedure to move is:
        // - log old position
        // - update position using old direction
        // - update direction.
        loop {
            assert!(
                (dr, dc) == (-1, 0)
                    || (dr, dc) == (1, 0)
                    || (dr, dc) == (0, -1)
                    || (dr, dc) == (0, 1)
            );

            // Log position
            if visited.contains(&position) {
                if position != (0, 0) {
                    return Evaluation::Incorrect; // we've looped back to a position we saw before, but not the start.
                }
                break; // candidate solution
            } else {
                visited.insert(position);
            }

            // Matching a '.' is the most interesting case here.
            match (board[position], (dr, dc)) {
                ('#', _) => return Evaluation::Incorrect,
                ('.', _) => return Evaluation::Incomplete,
                ('|' | 'F' | 'L', (_, -1)) => return Evaluation::Incorrect, // enter from right
                ('|' | 'J' | '7', (_, 1)) => return Evaluation::Incorrect,  // enter from left
                ('-' | 'F' | '7', (-1, _)) => return Evaluation::Incorrect, // enter from above
                ('-' | 'J' | 'L', (1, _)) => return Evaluation::Incorrect,  // enter from below
                _ => {
                    board[position] = '#';
                }
            }

            // Update position
            position = (
                position.0.wrapping_add_signed(dr),
                position.1.wrapping_add_signed(dc),
            );

            // Update direction
            let Some(tile) = board.get(position) else {
                return Evaluation::Incorrect; // we escaped the board
            };
            match tile {
                '#' | '.' | '-' | '|' => (), // no change to direction
                'L' | '7' => (dr, dc) = (dc, dr),
                'J' | 'F' => (dr, dc) = (-dc, -dr),
                other => panic!("unexpected symbol {other} on board"),
            }
        }

        // We went all the way around without escaping the board, bumping into a wall, or
        // intersecting the circuit before returning to the start. What we have is a circuit,
        // but is the entire board connected? This is why we replaced every position with '#'
        // during the traversal. Everything on the board should now be a '#'.
        if board.iter().all(|&c| c == '#') {
            Evaluation::Complete
        } else {
            Evaluation::Incorrect
        }
    }
}

#[derive(PartialEq, Debug)]
enum Evaluation {
    Incorrect,
    Incomplete,
    Complete,
}

impl Display for Mainboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..self.0.nrows() {
            for col in 0..self.0.ncols() {
                write!(
                    f,
                    "{}",
                    match self.0[(row, col)] {
                        '.' => '·',
                        '|' => '│',
                        '-' => '─',
                        'F' => '┌',
                        'L' => '└',
                        '7' => '┐',
                        'J' => '┘',
                        '#' => '█',
                        _ => panic!(),
                    }
                )?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod peaceful_parlor {
    use super::*;

    const SAMPLE1: &str = include_str!("../examples/day09-1.txt");
    const SAMPLE2: &str = include_str!("../examples/day09-2.txt");
    const SAMPLE3: &str = include_str!("../examples/day09-3.txt");

    #[test]
    fn fill1() {
        assert_eq!(Puzzle::new(SAMPLE1).solve().0, 290521);
    }

    #[test]
    fn fill2() {
        assert_eq!(Puzzle::new(SAMPLE2).0.print_time(), 50104);
    }

    #[test]
    fn fill3() {
        let p = Puzzle::new(SAMPLE3);
        assert_eq!(p.0.fill().print_time(), 1853455);
        // assert_eq!(p.solve().0, 1853455);
    }

    #[test]
    fn racetrack() {
        assert_eq!(Puzzle::new(SAMPLE2).0.test_circuit(), Evaluation::Complete);
        assert_eq!(
            Puzzle::new(SAMPLE1).0.fill().test_circuit(),
            Evaluation::Incomplete
        );
    }

    #[test]
    fn part2() {
        assert_eq!(Puzzle::new(SAMPLE1).solve().1, 662985);
    }
}
