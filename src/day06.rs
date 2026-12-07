use std::collections::{HashMap, HashSet, VecDeque};

use nalgebra::{DMatrix, Matrix3, Point2};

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
        let m = self.untangle();
        let n = m.nrows();
        let part1 = m[(n / 2, n / 2)];

        let pos1 = m.iter().position(|&x| x == 1).unwrap();
        let pos2 = m.iter().position(|&x| x == 2).unwrap();
        let pos3 = m.iter().position(|&x| x == 3).unwrap();
        let pos2026 = m
            .iter()
            .position(|&x| x == if cfg!(test) { 7 } else { 2026 })
            .unwrap();

        let row_and_column = |position| {
            // Remember, the iterator visited these in column-major order.
            let row = position % m.nrows();
            let col = position / m.nrows();
            Point2::new(row as f64, col as f64)
        };

        let px = [
            row_and_column(pos1),
            row_and_column(pos2),
            row_and_column(pos3),
        ];

        let x = Matrix3::from_columns(&[
            px[0].to_homogeneous(),
            px[1].to_homogeneous(),
            px[2].to_homogeneous(),
        ]);

        let x2026 = row_and_column(pos2026).to_homogeneous();

        let py = if cfg!(test) {
            [
                Point2::new(11.0, 20.0),
                Point2::new(10.0, 22.0),
                Point2::new(12.0, 20.0),
            ]
        } else {
            [
                Point2::new(47.0, 30.0),
                Point2::new(29.0, 59.0),
                Point2::new(56.0, 35.0),
            ]
        };

        let y = Matrix3::from_columns(&[
            py[0].to_homogeneous(),
            py[1].to_homogeneous(),
            py[2].to_homogeneous(),
        ]);

        // I have y and x. I need some M such that y = M * x,
        // so M = y * x^-1.
        let x_inverse = x.try_inverse().expect("inverse of x");

        // println!("{m}{x}{y}{x_inverse}");
        let part2 = y * x_inverse * x2026;

        (part1, format!("{},{}", part2[0].round(), part2[1].round()))
    }
}

impl Puzzle {
    // https://www.reddit.com/r/adventofcode/comments/1ye7rmb/2026_day_6_untangling_visualization/
    fn untangle(&self) -> DMatrix<usize> {
        let nrows = self.g.len().isqrt();
        let ncols = nrows;

        // We're going to start with one of these corners.
        let corners: Vec<_> = self
            .g
            .iter()
            .filter_map(|(u, edges)| if edges.len() == 2 { Some(*u) } else { None })
            .collect();

        // Take the first corner we can find. It doesn't matter which one.
        let a = corners[0];

        // Perform a BFS from that corner.
        let dist_a = self.bfs(a);

        // Now perform a second BFS from an adjacent corner.
        let b = if dist_a[corners[1]] < dist_a[corners[2]] {
            corners[1]
        } else {
            corners[2]
        };
        // The distance from b to vertex v is in the vth entry.
        let dist_b = self.bfs(b);

        // Boojum's algorithm has some tricky column/row arithmetic
        // to get the final order. We can be lazier than that by sorting.
        let mut ordered_tuples = Vec::new();

        for (vertex, (r, c)) in dist_a.into_iter().zip(dist_b).enumerate() {
            if self.g.contains_key(&vertex) {
                ordered_tuples.push((r + c, r, vertex))
            }
        }
        ordered_tuples.sort();
        DMatrix::from_row_iterator(nrows, ncols, ordered_tuples.into_iter().map(|(_, _, v)| v))
    }

    fn bfs(&self, src: usize) -> Vec<usize> {
        let mut distance = vec![None; 2027];
        distance[src] = Some(0);
        let mut frontier = VecDeque::from([(src, 0)]);
        while let Some((u, d)) = frontier.pop_front() {
            for &v in self.g[&u].iter() {
                if distance[v].is_none() {
                    distance[v] = Some(d + 1);
                    frontier.push_back((v, d + 1));
                }
            }
        }
        distance.into_iter().map(|opt| opt.unwrap_or(0)).collect()
    }

    // The idea here is that we can infer the fourth vertex d from
    //
    // a--b--
    // |  |
    // c--d--
    // |  |
    //
    // We just need the intersection of b and c's adjacencies, remove a, and we get d.
    //
    // From there, we can get the next b' and c' vertices (if present) by removing b
    // and c from d's edge set.
    //
    // Though I think this is a neat algorithm, it then fails to distinguish b from c
    // given a and d when we need to fill in the rest of the positions. Having only
    // the diagonal doesn't give us any information about which side of our matrix is
    // the upper and lower triangle.
    #[allow(unused)]
    fn interpolate(
        &self,
        a: usize,
        b: usize,
        c: usize,
        buf: &mut Vec<usize>,
    ) -> (usize, Option<(usize, usize)>) {
        buf.clear();
        buf.extend(self.g[&b].intersection(&self.g[&c]));
        assert_eq!(buf.len(), 2);
        let d = if buf[0] == a { buf[1] } else { buf[0] };

        if self.g[&d].len() == 2 {
            (d, None)
        } else {
            buf.clear();
            buf.extend(self.g[&d].iter().filter(|&x| x != &b && x != &c));
            (d, Some((buf[0], buf[1])))
        }
    }
}

#[cfg(test)]
mod obscured_airfield {
    use super::*;

    const SAMPLE: &str = include_str!("../examples/day06.txt");

    #[test]
    fn part1() {
        assert_eq!(Puzzle::new(SAMPLE).solve().0, 6);
    }

    #[test]
    fn part2() {
        assert_eq!(Puzzle::new(SAMPLE).solve().1, String::from("12,22"));
    }

    #[test]
    fn real() {
        let p = Puzzle::new(include_str!("../puzzles/day06.txt"));
        for i in 1..p.g.len() {
            assert!(p.g.contains_key(&i));
        }
        let mut k: Vec<_> = p.g.keys().collect();
        k.sort();
        println!("{:?}", k);
        p.solve();
    }
}
