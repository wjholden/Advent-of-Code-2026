use crate::Solver;

pub struct Puzzle {}

impl Solver<String, String> for Puzzle {
    fn new(_input: &str) -> Self {
        Self {}
    }

    fn solve(&self) -> (String, String) {
        (String::from("Merry"), String::from("Christmas"))
    }
}

#[cfg(test)]
mod puzzle_name {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Puzzle::new("").solve().0, "Merry")
    }
}
