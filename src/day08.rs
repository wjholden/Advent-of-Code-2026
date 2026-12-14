//! Took me a long time to spot this sequence.
//!
//! ```text
//! > head(data)
//! # A tibble: 6 × 5
//!       i  step     j     t parent
//!   <dbl> <dbl> <dbl> <dbl>  <dbl>
//! 1     5     1     0     1      0
//! 2     6     2     0     3      2
//! 3     7     2     1     3      1
//! 4     8     3     0     6      4
//! 5     9     3     1     6      3
//! 6    10     3     2     6      2
//! > lm(data = data, formula = parent ~ step + j)
//!
//! Call:
//! lm(formula = parent ~ step + j, data = data)
//!
//! Coefficients:
//! (Intercept)         step            j  
//!          -2            2           -1  
//! ```

use crate::Solver;

pub struct Puzzle {
    seed: String,
    start: usize,
    length: usize,
}

impl Solver<String, String> for Puzzle {
    fn new(input: &str) -> Self {
        let tokens: Vec<_> = input.split_ascii_whitespace().collect();
        Self {
            seed: tokens[1].to_owned(),
            start: tokens[4].parse().unwrap(),
            length: tokens[7].parse().unwrap(),
        }
    }

    fn solve(&self) -> (String, String) {
        let part1 = self.generate(&self.seed.as_bytes());
        let s = str::from_utf8(&part1).unwrap();
        let it = (self.start..self.start + self.length).map(|i| self.get(100000000000000 + i - 1));
        let part2 = String::from_iter(it);
        (s.to_owned(), part2)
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

    fn get(&self, i: usize) -> char {
        if i < self.seed.len() {
            return self.seed.as_bytes()[i] as char;
        }
        let b = self.seed.len(); // offset from seed length
        let s = 1 + inv_triangular(i - b); // step
        let j = i - triangular(s - 1) - b; // index within step
        let p = 2 * s - j - 2; // predecessor value that fills P[i]
        self.get(p)
    }
}

fn triangular(x: usize) -> usize {
    x * (x + 1) / 2
}

fn inv_triangular(t: usize) -> usize {
    (usize::isqrt(8 * t + 1) - 1) / 2
}

#[cfg(test)]
mod word_pass {
    use super::*;

    const SAMPLE: &str = include_str!("../examples/day08.txt");
    // const PUZZLE: &str = include_str!("../puzzles/day08.txt");

    #[test]
    fn test() {
        let p = Puzzle::new(SAMPLE);
        let (part1, part2) = p.solve();
        assert_eq!(part1, "dceacbed");
        assert_eq!(part2, "edebcaac");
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
    fn predict() {
        let p = Puzzle::new(SAMPLE);
        triangulate(p.seed.len());
    }

    fn triangulate(seed_length: usize) {
        let b = seed_length;
        // let T = |x: usize| x * (x + 1) / 2;
        // let T_inv = |t: usize| (usize::isqrt(8 * t + 1) - 1) / 2;
        let password = generate_sequence(100, b);
        let mut pw_it = password.iter().skip(b);
        let mut seq = b..;
        println!("i,step,j,t,parent");
        for s in 0..8 {
            for j in 0..s {
                let i = seq.next().unwrap();
                let step = 1 + inv_triangular(i - b);
                let t = triangular(step);
                let inner = i - triangular(step - 1) - b;
                let p = *pw_it.next().unwrap();
                println!("{i},{step},{inner},{t},{p}");

                // I can get the step from just b and i.
                assert_eq!(s, 1 + inv_triangular(i - b));

                // I can get j from the last step.
                assert_eq!(j, i - triangular(step - 1) - b);

                // So now we can get P[i] from our calculated step and j.
                assert_eq!(p, 2 * step - inner - 2);
            }
            // println!();
        }
    }

    fn generate_sequence(length: usize, seed_length: usize) -> Vec<usize> {
        let mut password = Vec::from_iter(0..seed_length);
        let mut n = 1;
        while password.len() < length {
            let start = n - 1;
            let end = 2 * n - 1;
            for c in (start..end).rev() {
                password.push(c);
            }
            // let slice = (&password[start..end]).to_owned();
            // for &c in slice.iter().rev() {
            //     password.push(c);
            // }
            n += 1;
        }
        password
    }
}
