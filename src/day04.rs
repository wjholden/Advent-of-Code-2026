use crate::Solver;

struct Barcode(String);

impl Barcode {
    fn optimize(&self) -> usize {
        let mut candidate = String::new();
        self.search(&mut candidate);
        println!("Optimal instructions for {}: {candidate}", self.0);
        candidate.len()
    }

    fn search(&self, candidate: &mut String) -> bool {
        let mut candidates = Vec::new();
        if candidate.len() > self.0.len() {
            return false;
        }
        for c in "roygbv".chars() {
            // Try pushing a symbol to the string.
            candidate.push(c);
            // Does it match? If yes, we found a solution.
            if self.try_match(&candidate) {
                candidates.push(candidate.clone());
                candidate.pop();
                continue;
            }
            // Otherwise, recurse to a longer string.
            // Did the longer string match? If yes, then that was a solution.
            let mut longer = candidate.clone();
            if self.search(&mut longer) {
                candidates.push(longer);
            }
            // Otherwise, we went down a dead end and need to unwind.
            candidate.pop();
        }
        if candidates.is_empty() {
            return false;
        } else {
            for c in candidates {
                if c.len() < candidate.len() {
                    *candidate = c.clone();
                }
            }
            true
        }
    }

    fn try_match(&self, candidate: &str) -> bool {
        for (x, y) in self.0.chars().zip(candidate.chars().cycle()) {
            if !(x == y || x == '?') {
                return false;
            }
        }
        true
    }
}

pub struct Puzzle {
    barcodes: Vec<Barcode>,
}

impl Solver for Puzzle {
    fn new(input: &str) -> Self {
        Self {
            barcodes: input
                .trim()
                .lines()
                .map(|line| Barcode(line.to_owned()))
                .collect(),
        }
    }

    fn solve(&self) -> (usize, usize) {
        (self.barcodes.iter().map(Barcode::optimize).sum(), 0)
    }
}

#[cfg(test)]
mod puzzle_name {
    use super::*;

    const SAMPLE: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn test1() {
        assert_eq!(Puzzle::new(SAMPLE).solve().0, 3 + 2 + 5 + 4 + 1 + 1);
    }
}
