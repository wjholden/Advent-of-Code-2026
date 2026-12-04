use crate::Solver;

pub struct Puzzle {}

impl Solver<usize, String> for Puzzle {
    fn new(_input: &str) -> Self {
        todo!()
    }

    fn solve(&self) -> (usize, String) {
        (0, String::from("Merry Christmas!"))
    }
}

// #[cfg(test)]
// mod puzzle_name {
//     // use super::*;

//     #[test]
//     fn test1() {
//         // todo!()
//     }
// }
