use std::collections::HashMap;

use crate::Solver;

pub struct Puzzle {
    seed: String,
    start: usize,
    length: usize,
}

impl Solver<String, usize> for Puzzle {
    fn new(input: &str) -> Self {
        let tokens: Vec<_> = input.split_ascii_whitespace().collect();
        Self {
            seed: tokens[1].to_owned(),
            start: tokens[4].parse().unwrap(),
            length: tokens[7].parse().unwrap(),
        }
    }

    fn solve(&self) -> (String, usize) {
        let part1 = self.generate(&self.seed.as_bytes());
        let s = str::from_utf8(&part1).unwrap();
        (s.to_owned(), 0)
    }
}

impl Puzzle {
    fn generate<A: Copy>(&self, domain: &[A]) -> Vec<A> {
        let mut password = Vec::from(domain);
        let mut n = 1;
        while password.len() < self.start + self.length {
            let start = n - 1;
            let end = 2 * n - 1;
            let slice = (&password[start..end]).to_owned();
            for &c in slice.iter().rev() {
                password.push(c);
            }
            n += 1;
        }
        password[self.start - 1..self.length + self.start - 1].to_vec()
    }

    fn generate_indices(&self) {
        let mut password = Vec::from_iter(1..=5);
        let mut n = 1;
        while password.len() < self.start + self.length {
            let start = n - 1;
            let end = 2 * n - 1;
            for i in (start..end).rev() {
                password.push(i + 1);
            }
            n += 1;
        }

        println!("x,y");
        password
            .iter()
            .enumerate()
            .for_each(|(x, y)| println!("{x},{y}"));

        // // println!("{password:?}");
        // for i in 0..password.len() - 1 {
        //     let a = password[i];
        //     let b = password[i + 1];

        //     // // Lower:
        //     // if i > 10 && a < b {
        //     //     println!("{i},{a}");
        //     // }

        //     // Upper
        //     if i > 10 && a < b {
        //         println!("{},{b}", i + 1);
        //     }
        // }
    }

    fn part2(&self) -> String {
        let mut history = HashMap::new();
        let mut obj = Puzzle {
            seed: String::default(),
            start: 0,
            length: self.length,
        };
        let domain: Vec<_> = self.seed.chars().collect();
        for start in 1..1000 {
            obj.start = start;
            let result = obj.generate(&domain).iter().collect::<String>();
            if let Some(previous) = history.get(&result) {
                println!(
                    "cycle is between current {start} and {previous} (len={})",
                    start - previous
                );
                // return String::default();
            } else {
                history.insert(result, start);
            }
        }
        unreachable!()
    }
}

#[cfg(test)]
mod word_pass {
    use super::*;

    const SAMPLE: &str = include_str!("../examples/day08.txt");

    #[test]
    fn test() {
        let p = Puzzle::new(SAMPLE);
        assert_eq!(p.solve().0, "dceacbed");
    }

    #[test]
    fn sequence() {
        let domain = [0, 1, 2, 3, 4];
        // let domain: Vec<_> = "rvjqnghc".chars().collect();
        for i in 60..200 {
            let p = Puzzle {
                seed: String::default(),
                start: i,
                length: 16,
            };
            let result = p
                .generate(&domain)
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join(",");
            println!("{i},{result}");
        }
    }

    #[test]
    fn p2() {
        let p = Puzzle::new(include_str!("../puzzles/day08.txt"));
        p.generate_indices();
    }
}
