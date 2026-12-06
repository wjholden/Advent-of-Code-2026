use std::collections::{HashMap, HashSet, VecDeque};

use nalgebra::{DMatrix, Matrix2, matrix};

use crate::Solver;

pub struct Puzzle {
    g: HashMap<usize, HashSet<usize>>,
}

impl Solver<usize, String> for Puzzle {
    fn new(input: &str) -> Self {
        let mut g: HashMap<usize, HashSet<usize>> = HashMap::new();
        for line in input.trim().lines() {
            let (u, out) = line.split_once("-").unwrap();
            let u = u.parse().unwrap();
            let v: Vec<_> = out
                .split(',')
                .map(|s| s.parse::<usize>().unwrap())
                .collect();
            g.entry(u).or_default().extend(&v);
            // Also make the graph symmetric.
            for v in v {
                g.entry(v).or_default().insert(u);
            }
        }
        Self { g }
    }

    fn solve(&self) -> (usize, String) {
        (self.part1(), self.part2())
    }
}

fn permutations() -> Vec<Matrix2<isize>> {
    let mut v = Vec::new();

    let identity = Matrix2::<isize>::identity();
    let reflect_x = matrix![-1, 0; 0, 1];
    let reflect_y = matrix![1, 0; 0, -1];
    let rotate = matrix![0, -1; 1, 0];
    // let rotate_r = matrix![0, 1; -1, 0];

    for x in [identity, reflect_x] {
        for y in [identity, reflect_y] {
            for r in [identity, rotate, rotate.pow(2), rotate.pow(3)] {
                let t = x * y * r;
                // println!("{t}");
                if !v.contains(&t) {
                    v.push(t);
                }
            }
        }
    }

    for v in v.iter() {
        println!("{v}");
    }

    v
}

impl Puzzle {
    fn untangle(&self) -> DMatrix<usize> {
        let nrows = self.g.len().isqrt();
        let ncols = nrows;
        let mut order = DMatrix::zeros(nrows, ncols);

        // We're going to start with one of these corners.
        let corners: Vec<_> = self
            .g
            .iter()
            .filter_map(|(u, edges)| if edges.len() == 2 { Some(*u) } else { None })
            .collect();

        // Take the first corner we can find. It doesn't matter which one.
        let mut a = corners[0];
        let mut it = self.g[&a].iter().copied();
        let mut b = it.next().unwrap();
        let mut c = it.next().unwrap();
        let mut intersections = Vec::<usize>::new();

        order[(0, 0)] = a;

        // The idea here is that we can infer the fourth vertex d from
        //
        // a--b--
        // |  |
        // c--d--
        // |  |
        //
        // We just need the intersection of b and c's adjacencies, remove a, and we get d.
        // Update a from d, then we have the next pair of b and c from the other two vertices
        // in d's edge set.
        for i in 1.. {
            intersections.clear();
            intersections.extend(self.g[&b].intersection(&self.g[&c]));
            assert_eq!(intersections.len(), 2);
            let d = if intersections[0] == a {
                intersections[1]
            } else {
                intersections[0]
            };
            order[(i, i)] = d;
            if self.g[&d].len() == 2 {
                // This should be the last one.
                assert_eq!(i, self.g.len().isqrt() - 1);
                break;
            }
            intersections.clear();
            intersections.extend(self.g[&d].iter().filter(|&x| x != &b && x != &c));
            a = d;
            b = intersections[0];
            c = intersections[1];
        }

        println!("{order}");

        // Now that we have the diagonal, we can apply the same algorithm to fill in the rest of the matrix.
        // Start with the upper triangle.
        for row in 0..nrows {}

        order
    }

    fn part1(&self) -> usize {
        // There are four corners that have two adjacencies.
        let first_corner = self.g.iter().find(|&(_, edges)| edges.len() == 2).unwrap();
        let mut it = first_corner.1.iter();
        let mut a = *first_corner.0;
        let mut b = *it.next().unwrap();
        let mut c = *it.next().unwrap();
        // The idea here is that we can infer the fourth vertex d from
        //
        // a--b--
        // |  |
        // c--d--
        // |  |
        //
        // We just need the intersection of b and c's adjacencies, remove a, and we get d.
        // Update a from d, then we have the next pair of b and c from the other two vertices
        // in d's edge set.
        let mut diagonal = vec![a];
        loop {
            let mut d: HashSet<_> = self.g[&b].intersection(&self.g[&c]).copied().collect();
            assert_eq!(d.len(), 2);
            d.remove(&a);
            a = *d.iter().next().unwrap();
            diagonal.push(a);

            if self.g[&a].len() == 2 {
                break;
            }
            let (b2, c2) = (b, c);
            let mut bc = self.g[&a].iter().filter(|&&u| u != b2 && u != c2);
            b = *bc.next().unwrap();
            c = *bc.next().unwrap();
        }
        diagonal[diagonal.len() / 2]
    }

    fn part2(&self) -> String {
        // I'm too sleepy to go all algorithmic right now. This problem isn't very big.
        let manhattan =
            |(r1, c1): (usize, usize), (r2, c2): (usize, usize)| r1.abs_diff(r2) + c1.abs_diff(c2);
        let start = if cfg!(test) { 7 } else { 2026 };
        let distances = self.bfs(start);
        let d1 = distances[&1];
        let d2 = distances[&2];
        let d3 = distances[&3];

        let pos1 = if cfg!(test) { (11, 20) } else { (47, 30) };
        let pos2 = if cfg!(test) { (10, 22) } else { (29, 59) };
        let pos3 = if cfg!(test) { (12, 20) } else { (56, 35) };

        // let n = self.g.len();
        for row in 1..=1000 {
            for col in 1..=1000 {
                let p2026 = (row, col);
                if d1 == manhattan(pos1, p2026)
                    && d2 == manhattan(pos2, p2026)
                    && d3 == manhattan(pos3, p2026)
                {
                    return format!("{row},{col}");
                }
            }
        }
        panic!("failed to find a solution")
    }

    // BFS-based exploration of the graph starting at 2026.
    fn bfs(&self, start: usize) -> HashMap<usize, usize> {
        let mut distances = HashMap::new();
        let mut frontier = VecDeque::new();
        frontier.push_back((start, 0));
        while let Some((vertex, distance)) = frontier.pop_front() {
            if distances.contains_key(&vertex) {
                continue;
            }
            distances.insert(vertex, distance);
            for neighbor in self.g[&vertex].iter() {
                if !distances.contains_key(neighbor) {
                    frontier.push_back((*neighbor, distance + 1));
                }
            }
        }
        distances
    }
}

#[cfg(test)]
mod obscured_airfield {
    use super::*;

    const SAMPLE: &str = include_str!("../examples/day06.txt");
    // const SAMPLE: &str = include_str!("../puzzles/day06.txt");

    #[test]
    fn test1() {
        assert_eq!(Puzzle::new(SAMPLE).solve().0, 6);
    }

    #[test]
    fn test2() {
        let p = Puzzle::new(SAMPLE);
        let distances = p.bfs(7);
        for (v, d) in [(1, 3), (2, 2), (3, 2)] {
            assert_eq!(distances[&v], d);
        }
    }

    #[test]
    fn test3() {
        let p = Puzzle::new(include_str!("../puzzles/day06.txt"));
        let distances = p.bfs(2026);
        assert!(distances.contains_key(&1));
        assert!(distances.contains_key(&2));
        assert!(distances.contains_key(&3));
    }

    #[test]
    fn test4() {
        assert_eq!(Puzzle::new(SAMPLE).solve().1, String::from("12,22"));
        Puzzle::new(SAMPLE).untangle();
        assert!(false);
    }

    #[test]
    fn test5() {
        Puzzle::new(SAMPLE).untangle();
    }
}
