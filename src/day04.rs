use crate::Solver;

struct Barcode(String);

impl Barcode {
    fn optimize(&self) -> usize {
        for i in 1.. {
            if self.deal(i) {
                return i;
            }
        }
        // In the worst case, i will be equal to the length of the input string.
        unreachable!()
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
    fn deal(&self, length: usize) -> bool {
        let mut v = Vec::from_fn(length, |_| None);
        for (i, c) in self.0.char_indices() {
            match v[i % length] {
                None | Some('?') => v[i % length] = Some(c),
                Some(x) if x != c && c != '?' => return false,
                Some(_) => (),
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
            self.barcodes.iter().map(Barcode::optimize).sum(),
            long_code.optimize(),
        )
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

    const LONG: &str = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

    #[test]
    fn test1() {
        assert_eq!(Puzzle::new(SAMPLE).solve().0, 3 + 2 + 5 + 4 + 1 + 1);
    }

    #[test]
    fn test2() {
        assert_eq!(Barcode(LONG.to_owned()).optimize(), 16);
    }
}
