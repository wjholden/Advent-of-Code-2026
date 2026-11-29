use std::{thread, time::Duration};

use crate::Solver;

pub struct Puzzle {}

impl Solver for Puzzle {
    fn new(_input: &str) -> Self {
        thread::sleep(Duration::from_secs(1));
        Self {}
    }

    fn solve(&self) -> (usize, usize) {
        thread::sleep(Duration::from_secs(2));
        (1, 2)
    }
}

#[cfg(test)]
mod puzzle_name {
    // use super::*;

    #[test]
    fn test1() {
        // todo!()
    }
}
