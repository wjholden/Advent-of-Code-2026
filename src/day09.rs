//! Well...that was a hard one.
use std::fmt::Display;

use nalgebra::DMatrix;

use crate::{DisjointSet, PathCompressedTreeDisjointSet, Solver, day09::Inference::*};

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
        let board = self.0.fill2(false).unwrap();
        let part1 = board.print_time();
        let board2 = self.0.fill2(true).unwrap();
        let part2 = board2.repair2().unwrap();
        (part1, part2)
    }
}

enum Inference {
    No,
    Maybe,
    Yes,
}

impl Mainboard {
    fn ok2(&self, c: char, p: (usize, usize)) -> bool {
        let (row, col) = p;
        let up = (row.wrapping_add_signed(-1), col.wrapping_add_signed(0));
        let down = (row.wrapping_add_signed(1), col.wrapping_add_signed(0));
        let left = (row.wrapping_add_signed(0), col.wrapping_add_signed(-1));
        let right = (row.wrapping_add_signed(0), col.wrapping_add_signed(1));

        let open_up = matches!(self.0.get(up), Some('F' | '7' | '|' | '.'));
        let open_down = matches!(self.0.get(down), Some('L' | 'J' | '|' | '.'));
        let open_left = matches!(self.0.get(left), Some('F' | 'L' | '-' | '.'));
        let open_right = matches!(self.0.get(right), Some('J' | '7' | '-' | '.'));

        let closed_up = matches!(self.0.get(up), None | Some('L' | 'J' | '-' | '#' | '.'));
        let closed_down = matches!(self.0.get(down), None | Some('F' | '7' | '-' | '#' | '.'));
        let closed_left = matches!(self.0.get(left), None | Some('J' | '7' | '|' | '#' | '.'));
        let closed_right = matches!(self.0.get(right), None | Some('F' | 'L' | '|' | '#' | '.'));

        match c {
            '-' => closed_up && closed_down && open_left && open_right,
            '|' => open_up && open_down && closed_left && closed_right,
            'L' => open_up && closed_down && closed_left && open_right,
            'J' => open_up && closed_down && open_left && closed_right,
            '7' => closed_up && open_down && open_left && closed_right,
            'F' => closed_up && open_down && closed_left && open_right,
            '#' => closed_up && closed_down && closed_left && closed_right,
            '.' => true,
            _ => unreachable!(),
        }
    }

    fn validate(&self) -> bool {
        if !self.vertical_parity2() || !self.horizontal_parity2() {
            return false;
        }

        let mut ds = PathCompressedTreeDisjointSet::new();
        for row in 0..self.0.nrows() {
            for col in 0..self.0.ncols() {
                ds.makeset((row, col));
            }
        }

        let mut cycle_closed = false;
        let mut steps = 0;

        for row in 0..self.0.nrows() {
            for col in 0..self.0.ncols() {
                let c = self.0[(row, col)];

                if matches!(c, '|' | '-' | 'F' | 'J' | '7' | 'L') {
                    steps += 1;
                }

                if !self.ok2(c, (row, col)) {
                    return false;
                } else {
                    if c == 'J'
                        && row > 0
                        && col > 0
                        && ds.find((row - 1, col)) == ds.find((row, col - 1))
                    {
                        cycle_closed = true;
                    }

                    let same_as_above = row > 0 && ds.find((row, col)) == ds.find((row - 1, col));
                    let same_as_left = col > 0 && ds.find((row, col)) == ds.find((row, col - 1));

                    if same_as_above && same_as_left {
                        // We built a circuit! Did this cover every non-wall tile?
                        cycle_closed = true;
                    }

                    if matches!(c, '-' | 'F' | 'L') {
                        ds.union((row, col), (row, col + 1));
                    }

                    if matches!(c, '|' | '7' | 'F') {
                        ds.union((row, col), (row + 1, col));
                    }
                }
            }
        }

        if cycle_closed && steps + self.wall_count() + self.unknown_count() != self.0.len() {
            return false;
        }

        true
    }

    fn vertical_parity2(&self) -> bool {
        'outer: for col in 0..self.0.ncols() {
            let mut outside = true;
            for row in 0..self.0.nrows() {
                let c = self.0[(row, col)];
                match c {
                    '.' => continue 'outer,
                    '-' | 'L' | 'F' => {
                        // These connect to the east. Cutting through them slices the circuit.
                        outside = !outside;
                    }
                    '|' | '7' | 'J' | '#' => {}
                    _ => unreachable!(),
                }
            }
            if !outside {
                return false;
            }
        }
        true
    }

    fn horizontal_parity2(&self) -> bool {
        'outer: for row in 0..self.0.nrows() {
            let mut outside = true;
            for col in 0..self.0.ncols() {
                let c = self.0[(row, col)];
                match c {
                    '.' => continue 'outer,
                    '|' | 'L' | 'J' => {
                        // These connect to the north.
                        outside = !outside;
                    }
                    '-' | '7' | 'F' | '#' => {}
                    _ => unreachable!(),
                }
            }
            if !outside {
                return false;
            }
        }
        true
    }

    fn up(&self, position: (usize, usize)) -> Option<char> {
        self.0
            .get((position.0.wrapping_sub(1), position.1))
            .copied()
    }

    fn down(&self, position: (usize, usize)) -> Option<char> {
        self.0.get((position.0 + 1, position.1)).copied()
    }

    fn left(&self, position: (usize, usize)) -> Option<char> {
        self.0
            .get((position.0, position.1.wrapping_sub(1)))
            .copied()
    }

    fn right(&self, position: (usize, usize)) -> Option<char> {
        self.0.get((position.0, position.1 + 1)).copied()
    }

    fn follow(&self, start: (usize, usize)) -> (usize, usize) {
        let mut position = start;
        assert_eq!(self.0[position], '.');
        let (mut dr, mut dc) = if matches!(self.up(position), Some('7' | 'F' | '|')) {
            (-1, 0)
        } else if matches!(self.down(position), Some('J' | 'L' | '|')) {
            (1, 0)
        } else if matches!(self.left(position), Some('L' | 'F' | '-')) {
            (0, -1)
        } else if matches!(self.right(position), Some('J' | '7' | '-')) {
            (0, 1)
        } else {
            return position;
        };

        loop {
            position = (
                position.0.wrapping_add_signed(dr),
                position.1.wrapping_add_signed(dc),
            );
            if position == start || self.0[position] == '.' {
                break;
            }
            (dr, dc) = match self.0[position] {
                '-' | '|' => (dr, dc),
                'F' | 'J' => (-dc, -dr),
                '7' | 'L' => (dc, dr),
                _ => unreachable!(),
            }
        }

        position
    }

    fn wall_count(&self) -> usize {
        self.0.iter().filter(|&&c| c == '#').count()
    }

    fn unknown_count(&self) -> usize {
        self.0.iter().filter(|&&c| c == '.').count()
    }

    fn fill2(&self, part2: bool) -> Option<Self> {
        let mut mainboard = self.clone();

        loop {
            let mut change_count = 0;
            // Are we really going to have to walk every position every time?
            for row in 0..mainboard.0.nrows() {
                for col in 0..mainboard.0.ncols() {
                    let position = (row, col);

                    // We can only attempt inference on the damaged traces.
                    if mainboard.0[position] != '.' {
                        continue;
                    }

                    let mut top_open = match mainboard.up(position) {
                        None | Some('#' | '-' | 'L' | 'J') => No,
                        Some('.') => Maybe,
                        Some('|' | 'F' | '7') => Yes,
                        Some(c) => panic!("unexpected symbol {c}"),
                    };
                    let mut bottom_open = match mainboard.down(position) {
                        None | Some('#' | '-' | 'F' | '7') => No,
                        Some('.') => Maybe,
                        Some('|' | 'J' | 'L') => Yes,
                        Some(c) => panic!("unexpected symbol {c}"),
                    };
                    let mut left_open = match mainboard.left(position) {
                        None | Some('#' | '|' | 'J' | '7') => No,
                        Some('.') => Maybe,
                        Some('-' | 'F' | 'L') => Yes,
                        Some(c) => panic!("unexpected symbol {c}"),
                    };
                    let mut right_open = match mainboard.right(position) {
                        None | Some('#' | '|' | 'F' | 'L') => No,
                        Some('.') => Maybe,
                        Some('-' | 'J' | '7') => Yes,
                        Some(c) => panic!("unexpected symbol {c}"),
                    };

                    if part2 {
                        // https://www.reddit.com/r/adventofcode/comments/1ygmub6/comment/19tw1yge6jphf/
                        // This third rule is noticeably more complicated to implement,
                        // but it's actually sufficient when combined with the first two:
                        // If you're between 1 open trace, 1 wall, and 2 free tiles, follow
                        // the open trace until you reach a free tile. If it's one of the 2
                        // free tiles from before, pretend it's a wall and apply the "If
                        // you're next to two walls" rule. (So essentially a one-step lookahead
                        // if you'd be forced to close a loop early)
                        let mut num_open = 0;
                        let mut num_closed = 0;
                        for state in [&top_open, &bottom_open, &left_open, &right_open] {
                            match state {
                                No => num_closed += 1,
                                Maybe => (),
                                Yes => num_open += 1,
                            }
                        }

                        if num_open == 1 && num_closed == 1 {
                            let p = mainboard.follow(position);
                            if p == (row.wrapping_sub(1), col) {
                                top_open = No;
                            } else if p == (row + 1, col) {
                                bottom_open = No;
                            } else if p == (row, col.wrapping_sub(1)) {
                                left_open = No;
                            } else if p == (row, col + 1) {
                                right_open = No;
                            }
                        }
                    }

                    // Simple true/false matching isn't enough. We need three states.
                    let change = match (top_open, bottom_open, left_open, right_open) {
                        (No, No, No, _) | (No, No, _, No) | (No, _, No, No) | (_, No, No, No) => {
                            return None;
                        }
                        (Maybe, Maybe, Maybe, _)
                        | (Maybe, Maybe, _, Maybe)
                        | (Maybe, _, Maybe, Maybe)
                        | (_, Maybe, Maybe, Maybe) => None,
                        (Yes, Yes, Yes, _)
                        | (Yes, Yes, _, Yes)
                        | (Yes, _, Yes, Yes)
                        | (_, Yes, Yes, Yes) => return None,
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
                        mainboard.0[position] = c;
                        change_count += 1;
                    }
                }
            }
            if change_count == 0 {
                break;
            }
        }

        if mainboard.validate() {
            Some(mainboard)
        } else {
            None
        }
    }

    fn repair2(&self) -> Option<usize> {
        let mut next_move = (0, 0);
        let mut next_score = usize::MAX;
        let moves = ['F', 'J', 'L', '7', '-', '|'];
        for row in 0..self.0.nrows() {
            for col in 0..self.0.ncols() {
                let c = self.0[(row, col)];
                if c != '.' {
                    continue;
                }
                let possible_moves = moves.iter().filter(|&&x| self.ok2(x, (row, col))).count();

                if possible_moves < next_score {
                    next_move = (row, col);
                    next_score = possible_moves;
                }
            }
        }

        // assert!(next_score > 0);
        if next_score == usize::MAX {
            // No legal move because there's nothing to do!
            return Some(self.print_time());
        } else if next_score == 0 {
            // There's a '.' on the board with no legal moves.
            return None;
        }

        for &decision in moves.iter().filter(|&&x| self.ok2(x, next_move)) {
            let mut m = self.0.clone();
            m[next_move] = decision;
            let Some(child) = Mainboard(m).fill2(true) else {
                continue;
            };
            match child.test_circuit() {
                // Incorrect tells us that this is no longer a candidate solution
                // and there is no need to continue on this branch.
                Evaluation::Incorrect => continue,
                // Incomplete means that we _might_ be on a branch that leads to
                // the solution. This is the recursive case.
                Evaluation::Incomplete => {
                    if let solution = child.repair2()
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
        let board = &self.0;
        let mut steps = 0;
        let mut position = (0usize, 0usize);
        let (mut dr, mut dc) = (0isize, 1isize);
        assert_eq!(board[position], 'F');
        // let mut visited = HashSet::new();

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

            // Matching a '.' is the most interesting case here.
            match (board[position], (dr, dc)) {
                ('#', _) => return Evaluation::Incorrect,
                ('.', _) => return Evaluation::Incomplete,
                ('|' | 'F' | 'L', (_, -1)) => return Evaluation::Incorrect, // enter from right
                ('|' | 'J' | '7', (_, 1)) => return Evaluation::Incorrect,  // enter from left
                ('-' | 'F' | '7', (-1, _)) => return Evaluation::Incorrect, // enter from above
                ('-' | 'J' | 'L', (1, _)) => return Evaluation::Incorrect,  // enter from below
                _ => {
                    // board[position] = '#';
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

            steps += 1;
            if position == (0, 0) {
                break;
            }
        }

        // We went all the way around without escaping the board, bumping into a wall, or
        // intersecting the circuit before returning to the start. What we have is a circuit,
        // but is the entire board connected? This is why we replaced every position with '#'
        // during the traversal. Everything on the board should now be a '#'.
        // if board.iter().all(|&c| c == '#') {
        //     Evaluation::Complete
        // } else {
        //     Evaluation::Incorrect
        // }
        // Count the number of '#' barriers.
        let walls = board.iter().filter(|&&c| c == '#').count();
        if walls + steps == board.len() {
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
        assert_eq!(p.0.fill2(false).unwrap().print_time(), 1853455);
    }

    #[test]
    fn racetrack() {
        assert_eq!(Puzzle::new(SAMPLE2).0.test_circuit(), Evaluation::Complete);
        assert_eq!(
            Puzzle::new(SAMPLE1).0.fill2(false).unwrap().test_circuit(),
            Evaluation::Incomplete
        );
    }

    #[test]
    fn part2() {
        assert_eq!(Puzzle::new(SAMPLE1).solve().1, 662985);
    }
}
