use std::{thread, time::Duration};

use crate::Solver;

pub struct Puzzle {}

impl Solver for Puzzle {
    fn new(_input: &str) -> Self {
        thread::sleep(Duration::from_secs(3));
        Self {}
    }

    fn solve(&self) -> (String, String) {
        (1.to_string(), 2.to_string())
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
