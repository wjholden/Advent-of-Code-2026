use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use nalgebra::DMatrix;

use crate::Solver;

type Point = (usize, usize);

struct Region {
    area: DMatrix<char>,
    robots: Vec<Point>,
    shelters: Vec<Point>,
}

impl Region {
    fn new(region: &str) -> Self {
        let rows = region.lines().count();
        let cols = region.lines().next().unwrap().len();
        let mut robots = Vec::new();
        let mut shelters = Vec::new();
        let mut area = DMatrix::from_row_iterator(
            rows,
            cols,
            region.trim().chars().filter(|c| !c.is_whitespace()),
        );
        for row in 0..rows {
            for col in 0..cols {
                if area[(row, col)] == '@' {
                    area[(row, col)] = '.';
                    robots.push((row, col));
                } else if area[(row, col)] == 'S' {
                    area[(row, col)] = '.';
                    shelters.push((row, col));
                }
            }
        }
        robots.shrink_to_fit();
        shelters.shrink_to_fit();
        Self {
            area,
            robots,
            shelters,
        }
    }

    fn bfs(&self, robot_id: usize) -> (usize, Point) {
        let start = [(self.robots[robot_id], 0)];
        let mut distance = HashMap::from(start);
        let mut frontier = VecDeque::from(start);
        let mut reachable_shelters = Vec::with_capacity(1);
        while let Some(((r, c), d)) = frontier.pop_front() {
            for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let next = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));

                if distance.contains_key(&next) {
                    continue;
                }

                if self.shelters.contains(&next) {
                    reachable_shelters.push(next);
                }

                match self.area.get(next) {
                    None | Some('#') => (),
                    Some('.') => {
                        distance.insert(next, d + 1);
                        frontier.push_back((next, d + 1));
                    }
                    Some(c) => panic!("unexpected value in area {c}"),
                }
            }
        }
        assert_eq!(reachable_shelters.len(), 1);
        let d = distance[&reachable_shelters[0]];
        (d, reachable_shelters[0])
    }

    // We expect to find exactly one shelter and zero other robots in this area.
    fn is_crash_possible(&self) -> (usize, Vec<Point>) {
        (0..self.robots.len()).fold(
            (0, Vec::new()),
            |(mut instruction_count, mut shelters), i| {
                let (instructions, shelter) = self.bfs(i);
                shelters.push(shelter);
                instruction_count += instructions;
                (instruction_count, shelters)
            },
        )
    }

    fn inv_bfs(&self, src: Point) -> HashMap<Point, usize> {
        assert_eq!(self.area[src], '.');
        let mut distance = HashMap::from([(src, 0)]);
        let mut frontier = VecDeque::from([(src, 0)]);
        while let Some(((r, c), d)) = frontier.pop_front() {
            for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let next = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));

                if distance.contains_key(&next) {
                    continue;
                }

                match self.area.get(next) {
                    None | Some('#') => (),
                    Some('.') => {
                        distance.insert(next, d + 1);
                        frontier.push_back((next, d + 1));
                    }
                    Some(c) => panic!("unexpected value in area {c}"),
                }
            }
        }
        distance
    }

    fn astar(&self, goal: Vec<Point>) -> usize {
        let mut discovered = HashMap::new();
        assert_eq!(self.robots.len(), goal.len());

        let distances: Vec<_> = goal.iter().map(|point| self.inv_bfs(*point)).collect();

        // Miraculous improvement. Originally, I was using Manhattan distance for our heuristic for the robot reaching the goal.
        // This turned out to be far too slow. Manhattan distance dramatically overestimated the total distance, and it wasn't
        // necessary because we can easily run BFS for an exact optimal distance. Also, it turns out that we needed to take the
        // maximum of these distances, as it is the max that determines how many steps we need to reach the solution.
        let heuristic = |state: &Vec<Point>| {
            state
                .iter()
                .zip(&distances)
                .map(|(position, known_distance)| known_distance[position])
                .max()
                .unwrap_or(0)
        };

        let start = self.robots.clone();
        discovered.insert(start.clone(), 0);
        let h = heuristic(&start);
        let mut q = BinaryHeap::from([Reverse((h, h, 0, start))]);
        while let Some(Reverse((_, _, d, state))) = q.pop() {
            if state == goal {
                return d;
            }

            for position in state.iter() {
                assert_eq!(self.area[*position], '.');
            }

            for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let new_state: Vec<Point> = state
                    .iter()
                    .cloned()
                    .map(|(r, c)| {
                        let candidate = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));
                        match self.area.get(candidate) {
                            Some('.') => candidate,
                            None | Some('#') => (r, c),
                            Some(_) => panic!(),
                        }
                    })
                    .collect();

                // Maybe we've seen this before with a shorter path.
                if discovered
                    .get(&new_state)
                    .is_some_and(|&old_distance| old_distance <= d + 1)
                {
                    continue;
                }
                // Otherwise we've discovered a better solution.
                discovered.insert(new_state.clone(), d + 1);
                let h = heuristic(&new_state);
                q.push(Reverse((h + d + 1, h, d + 1, new_state)));
            }
        }

        unreachable!()
    }
}

pub struct Puzzle(Vec<Region>);

impl Solver for Puzzle {
    fn new(input: &str) -> Self {
        Self(input.split("\n\n").map(Region::new).collect())
    }

    fn solve(&self) -> (usize, usize) {
        let mut part1 = 1;
        let mut part2 = 1;
        for region in self.0.iter() {
            let (instructions, goal) = region.is_crash_possible();
            part1 *= instructions;
            part2 *= region.astar(goal);
        }
        (part1, part2)
    }
}

#[cfg(test)]
mod icy_expanse {
    use super::*;

    const SAMPLE: &str = include_str!("../examples/day10.txt");
    // const PUZZLE: &str = include_str!("../puzzles/day10.txt");

    #[test]
    fn test1() {
        let p = Puzzle::new(SAMPLE);
        assert_eq!(p.solve().0, 48384)
    }

    #[test]
    fn test2() {
        let p = Puzzle::new(SAMPLE);
        assert_eq!(p.solve().1, 21 * 16 * 34)
    }
}
