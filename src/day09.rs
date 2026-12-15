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
        (self.part1(), 0)
    }
}

impl Puzzle {
    fn part1(&self) -> usize {
        let filled = self.0.fill();
        filled.print_time()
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
                        | (_, Yes, Yes, Yes) => {
                            panic!("unexpected state with three or four open")
                        }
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

    fn is_circuit(&self) -> bool {
        if self.0.iter().any(|&c| c == '.') {
            return false;
        }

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
            // Log position
            if visited.contains(&position) {
                if position != (0, 0) {
                    println!("self loop");
                    return false; // we've looped back to a position we saw before, but not the start.
                }
                break; // candidate solution
            } else {
                visited.insert(position);
            }

            if board[position] == '#' {
                // we ran into a wall before finishing the circuit
                return false;
            } else {
                board[position] = '#';
            }

            // Update position
            position = (
                position.0.wrapping_add_signed(dr),
                position.1.wrapping_add_signed(dc),
            );

            // Update direction
            let Some(tile) = board.get(position) else {
                return false; // we escaped the board
            };
            match tile {
                '#' | '-' | '|' => (), // no change
                'L' | '7' => (dr, dc) = (dc, dr),
                'J' | 'F' => (dr, dc) = (-dc, -dr),
                other => panic!("unexpected symbol {other} on board"),
            }
        }

        // We went all the way around without escaping the board, bumping into a wall, or
        // intersecting the circuit before returning to the start. What we have is a circuit,
        // but is the entire board connected? This is why we replaced every position with '#'
        // during the traversal. Everything on the board should now be a '#'.
        board.iter().all(|&c| c == '#')
    }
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
        assert_eq!(Puzzle::new(SAMPLE2).solve().0, 50104);
    }

    #[test]
    fn fill3() {
        assert_eq!(Puzzle::new(SAMPLE3).solve().0, 1853455);
    }

    #[test]
    fn fill4() {
        Puzzle::new(include_str!("../puzzles/day09.txt")).part1();
    }

    #[test]
    fn racetrack() {
        assert!(Puzzle::new(SAMPLE2).0.is_circuit());
        assert!(!Puzzle::new(SAMPLE1).0.fill().is_circuit());
    }
}
