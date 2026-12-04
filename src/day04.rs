use crate::Solver;

struct Barcode(String);

impl Barcode {
    fn optimize(&self) -> usize {
        let n = self.0.len();
        // Small optimization here: you can save some heap allocations by reusing
        // this buffer for the candidate solutions. It's not really that amazing.
        let mut buf = vec![None; n];
        for i in 1..n {
            if self.deal(i, &mut buf[..i]) {
                return i;
            }
        }
        // In the worst case, i will be equal to the length of the input string.
        return n;
    }

    // See https://www.reddit.com/r/adventofcode/comments/1yclrdx/reading_2026_day_4_part_2_in_despair_until/
    // Think of this like we're dealing cards in a cycle of fixed length.
    // Initially, we don't know what anything is, so the vector is all Nones.
    // We draw a card. If it's a '?', go ahead and record that for later.
    // If it wasn't a '?', record that value in the vector. Continue dealing.
    // After that first round of fixed length completes, we're going to start
    // comparing the cards we deal to those we've already dealt. If we dealt
    // a '?', overwrite that with a letter if we see one. If we dealt a letter,
    // then we have to match that exactly. If we didn't run into any contradiction
    // by the time we deal all the cards then our generated vector is the shortest
    // possible solution. Note that the solution might contain '?' still, but it
    // cannot contain None.
    fn deal(&self, length: usize, v: &mut [Option<char>]) -> bool {
        v.fill(None);
        for (i, c) in self.0.char_indices() {
            let j = i % length;
            match (v[j], c) {
                (None | Some('?'), _) => v[j] = Some(c),
                (Some(_), '?') => (),
                (Some(x), y) if x == y => (),
                (Some(_), _) => return false,
            }
        }
        assert!(!v.contains(&None));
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
        let long_code = Barcode(self.barcodes.iter().fold(String::new(), |mut acc, b| {
            acc.push_str(&b.0);
            acc
        }));
        (
            // par_iter from Rayon actually makes this slower, not faster.
            self.barcodes.iter().map(Barcode::optimize).sum(),
            long_code.optimize(),
        )
    }
}

#[cfg(test)]
mod perilous_pier {
    use super::*;

    const SAMPLE: &str = include_str!("../examples/day04-1.txt");

    const LONG: &str = include_str!("../examples/day04-2.txt");

    #[test]
    fn part1() {
        assert_eq!(Puzzle::new(SAMPLE).solve().0, 3 + 2 + 5 + 4 + 1 + 1);
    }

    #[test]
    fn part2() {
        assert_eq!(Puzzle::new(LONG).solve().1, 16);
    }

    #[test]
    fn extra() {
        // https://www.reddit.com/r/adventofcode/comments/1yctj2l/comment/19tmhvowdtwci/
        assert_eq!(Barcode("r?b".to_owned()).optimize(), 3);
    }
}
