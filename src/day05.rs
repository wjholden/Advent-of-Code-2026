use std::collections::HashSet;

use crate::Solver;

#[derive(Debug, Copy, Clone)]
enum Button {
    Literal(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

#[derive(Debug, PartialEq, Eq)]
struct Microwave(usize);

impl Microwave {
    fn press(&mut self, button: &Button) {
        let result = match *button {
            Button::Literal(x) => self.0 * 10 + x,
            Button::Multiply(x) => self.0 * x,
            Button::Divide(x) => self.0 / x,
            Button::Replace(x, y) => {
                // 0 is a special case.
                if self.0 == 0 {
                    if x == 0 { y } else { 0 }
                } else {
                    let mut v = 0;
                    for d in 0..=self.0.ilog10() {
                        let place = 10usize.pow(d);
                        let z = (self.0 / place) % 10;
                        v += if z == x { y } else { z } * place;
                    }
                    v
                }
            }
            Button::Oct => {
                // The below is only marginally faster than formatting the
                // number as a string ("{:o}") and then parsing it back as
                // a numeric type.
                let mut dec = self.0;
                let mut oct = 0;
                let mut place = 1;
                while dec > 0 {
                    oct += place * (dec % 8);
                    place *= 10;
                    dec /= 8;
                }
                oct
            }
            Button::Bksp => self.0 / 10,
        };
        self.0 = if result > 9999 { self.0 } else { result }
    }
}

pub struct Puzzle {
    buttons: Vec<Button>,
}

impl Solver for Puzzle {
    fn new(input: &str) -> Self {
        let mut buttons = Vec::new();
        for word in input.split_whitespace() {
            let word = word.trim_matches(['[', ']']);
            let button = if word == "bksp" {
                Button::Bksp
            } else if word == "oct" {
                Button::Oct
            } else if let Some(v) = word.strip_prefix("*") {
                Button::Multiply(v.parse().unwrap())
            } else if let Some(v) = word.strip_prefix("/") {
                Button::Divide(v.parse().unwrap())
            } else if word.contains("->") {
                Button::Replace(word[..1].parse().unwrap(), word[3..].parse().unwrap())
            } else {
                Button::Literal(word.parse().unwrap())
            };
            buttons.push(button);
        }
        Self { buttons }
    }

    fn solve(&self) -> (usize, usize) {
        let mut obtainable_numbers = HashSet::new();
        // obtainable_numbers.insert(0);
        self.part1(&mut obtainable_numbers, 0, 0, Some(3));
        let part1 = obtainable_numbers.iter().sum();
        obtainable_numbers.clear();
        self.part1(&mut obtainable_numbers, 0, 0, None);
        let part2 = obtainable_numbers.iter().sum();
        (part1, part2)
    }
}

impl Puzzle {
    fn part1(
        &self,
        obtainable_numbers: &mut HashSet<usize>,
        depth: usize,
        value: usize,
        limit: Option<usize>,
    ) {
        let inserted = obtainable_numbers.insert(value);
        if limit == Some(depth) || (limit.is_none() && !inserted) {
            return;
        }
        for button in self.buttons.iter() {
            let mut microwave = Microwave(value);
            microwave.press(button);
            self.part1(obtainable_numbers, depth + 1, microwave.0, limit);
        }
    }
}

#[cfg(test)]
mod rhythmic_factory {
    use super::*;

    const SAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn part1() {
        assert_eq!(Puzzle::new(SAMPLE).solve().0, 4268)
    }

    #[test]
    fn part2() {
        assert_eq!(Puzzle::new(SAMPLE).solve().1, 35332647)
    }

    #[test]
    fn buttons() {
        for (mut screen, button, output) in [
            (Microwave(0), Button::Literal(3), Microwave(3)),
            (Microwave(123), Button::Multiply(11), Microwave(1353)),
            (Microwave(118), Button::Divide(7), Microwave(16)),
            (Microwave(16), Button::Divide(7), Microwave(2)),
            (Microwave(101), Button::Replace(1, 8), Microwave(808)),
            (Microwave(0), Button::Replace(0, 8), Microwave(8)),
            (Microwave(123), Button::Oct, Microwave(173)),
            (Microwave(173), Button::Oct, Microwave(255)),
            (Microwave(26), Button::Bksp, Microwave(2)),
            (Microwave(2), Button::Bksp, Microwave(0)),
        ] {
            screen.press(&button);
            assert_eq!(screen, output);
        }
    }

    #[test]
    fn four_digit_limit() {
        for (mut screen, button, output) in [
            (Microwave(4096), Button::Multiply(2), Microwave(8192)),
            (Microwave(8192), Button::Multiply(2), Microwave(8192)),
        ] {
            screen.press(&button);
            assert_eq!(screen, output);
        }
    }
}
