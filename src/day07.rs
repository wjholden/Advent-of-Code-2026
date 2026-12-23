//! https://www.reddit.com/r/adventofcode/comments/1yf50r9/2026_day_7_lava_flows/
//! I, too, lost a lot of time searching for an X in a scatter plot.
//!
//! https://asibahi.github.io/thoughts/a-gentle-introduction-to-z3/ was very helpful.

use std::collections::{HashMap, HashSet, VecDeque};

use nalgebra::{Point2, Translation2};
use z3::ast::Real;

use crate::Solver;

#[derive(Debug)]
enum Instruction {
    At {
        point: Point2<isize>,
    },
    From {
        distance: Translation2<isize>,
        other: String,
    },
    Between {
        end1: String,
        end2: String,
    },
}

impl From<&str> for Instruction {
    fn from(tokens: &str) -> Self {
        let tokens: Vec<_> = tokens.split([' ', ',']).collect();
        if tokens.contains(&"at") {
            let x = tokens[2].parse().expect("x in an 'at' instruction");
            let y = tokens[3].parse().expect("y in an 'at' instruction");
            Instruction::At {
                point: Point2::new(x, y),
            }
        } else if tokens.contains(&"from") {
            let other = tokens[4].to_owned();
            let dx = tokens[1].parse().expect("dx in a 'from' instruction");
            let dy = tokens[2].parse().expect("dy in a 'from' instruction");
            let distance = Translation2::new(dx, dy);
            Instruction::From { other, distance }
        } else if tokens.contains(&"between") {
            let end1 = tokens[2].to_owned();
            let end2: String = tokens[4].to_owned();
            Instruction::Between { end1, end2 }
        } else {
            panic!("this line does not contain a recognized instruction");
        }
    }
}

pub struct Puzzle(HashMap<String, Vec<Instruction>>);

type KnowledgeBase = HashMap<String, Point2<isize>>;

impl Solver<String, String> for Puzzle {
    fn new(input: &str) -> Self {
        // let mut vertices = HashSet::new();
        let mut instructions = HashMap::new();
        for line in input.trim().lines() {
            let (location, rest) = line.split_once(' ').unwrap();
            let instruction = Instruction::from(rest);
            instructions
                .entry(location.to_owned())
                .or_insert(Vec::new())
                .push(instruction);
        }
        Self(instructions)
    }

    fn solve(&self) -> (String, String) {
        let mut knowledge = HashMap::new();
        self.infer("SHOVEL", &mut knowledge);
        let shovel = knowledge.get("SHOVEL").expect("location of the shovel");
        let part1 = format!("{},{}", shovel[0], shovel[1]);

        (part1, self.part2())
    }
}

impl<'a> Puzzle {
    fn infer(&self, need: &str, knowledge: &mut KnowledgeBase) -> bool {
        if knowledge.contains_key(need) {
            return false;
        }

        if let Some(instructions) = self.0.get(need) {
            for instruction in instructions {
                let point = match instruction {
                    Instruction::At { point } => *point,
                    Instruction::Between { end1, end2 } => {
                        self.infer(end1, knowledge);
                        self.infer(end2, knowledge);
                        let p1 = knowledge[end1];
                        let p2 = knowledge[end2];
                        let x = (p1.x + p2.x) / 2;
                        let y = (p1.y + p2.y) / 2;
                        Point2::new(x, y)
                    }
                    Instruction::From { distance, other } => {
                        self.infer(other, knowledge);
                        distance.transform_point(&knowledge[other])
                    }
                };
                knowledge.insert(need.to_owned(), point);
            }
            return true;
        }
        false
    }

    fn edges(&'a self) -> HashMap<&'a str, Vec<&'a str>> {
        let mut e = HashMap::new();
        for (u, instructions) in self.0.iter() {
            for instruction in instructions.iter() {
                match instruction {
                    Instruction::At { .. } => continue,
                    Instruction::From { other, .. } => {
                        e.entry(u.as_str())
                            .or_insert(Vec::new())
                            .push(other.as_str());
                        e.entry(other.as_str())
                            .or_insert(Vec::new())
                            .push(u.as_str());
                    }
                    Instruction::Between { end1, end2 } => {
                        e.entry(u.as_str())
                            .or_insert(Vec::new())
                            .push(end1.as_str());
                        e.entry(u.as_str())
                            .or_insert(Vec::new())
                            .push(end2.as_str());
                        e.entry(end1.as_str())
                            .or_insert(Vec::new())
                            .push(u.as_str());
                        e.entry(end2.as_str())
                            .or_insert(Vec::new())
                            .push(u.as_str());
                    }
                }
            }
        }
        e
    }

    fn bfs(&'a self, start: &'a str) -> HashSet<&'a str> {
        let mut component = HashSet::from([start]);
        let mut frontier = VecDeque::from([start]);
        let edges = self.edges();
        while let Some(u) = frontier.pop_front() {
            if let Some(adj) = edges.get(u) {
                for &v in adj {
                    if component.insert(v) {
                        frontier.push_back(v);
                    }
                }
            }
        }
        component
    }

    #[allow(dead_code)]
    fn to_z3(&self) {
        let domain = self.bfs("X");

        println!("from z3 import *");
        println!("solver = z3.Solver()");

        for variable in domain.iter() {
            // This was the biggest surprise of them all: some coordinates are not integers!
            println!("{variable}_x = z3.Real('{variable}_x')");
            println!("{variable}_y = z3.Real('{variable}_y')");
        }

        for &variable in domain.iter() {
            if let Some(instructions) = self.0.get(variable) {
                for instruction in instructions {
                    match instruction {
                        Instruction::At { point } => {
                            println!("solver.add({variable}_x == {})", point.x);
                            println!("solver.add({variable}_y == {})", point.y);
                        }
                        Instruction::From { distance, other } => {
                            println!("solver.add({variable}_x == {other}_x + {})", distance.x);
                            println!("solver.add({variable}_y == {other}_y + {})", distance.y);
                        }
                        Instruction::Between { end1, end2 } => {
                            println!("solver.add({variable}_x == ({end1}_x + {end2}_x)/2)");
                            println!("solver.add({variable}_y == ({end1}_y + {end2}_y)/2)");
                        }
                    }
                }
            }
        }
    }

    fn part2(&self) -> String {
        let domain = self.bfs("X");
        let variables = domain.iter().fold(HashMap::new(), |mut dict, variable| {
            let x = Real::new_const(format!("{variable}_x"));
            let y = Real::new_const(format!("{variable}_y"));
            dict.insert(String::from(*variable), [x, y]);
            dict
        });

        let solver = z3::Solver::new();

        for variable in domain {
            let Some(instructions) = self.0.get(variable) else {
                continue;
            };
            let [x, y] = &variables[variable];
            for instruction in instructions {
                match instruction {
                    Instruction::At { point } => {
                        solver.assert(x.eq(Real::from_rational(point.x as i64, 1)));
                        solver.assert(y.eq(Real::from_rational(point.y as i64, 1)));
                    }
                    Instruction::From { distance, other } => {
                        let dx = Real::from_rational(distance.x as i64, 1);
                        let dy = Real::from_rational(distance.y as i64, 1);
                        let [other_x, other_y] = &variables[other];
                        solver.assert(x.eq(other_x + dx));
                        solver.assert(y.eq(other_y + dy));
                    }
                    Instruction::Between { end1, end2 } => {
                        let [end1_x, end1_y] = &variables[end1];
                        let [end2_x, end2_y] = &variables[end2];
                        solver.assert((x * Real::from_rational(2, 1)).eq(end1_x + end2_x));
                        solver.assert((y * Real::from_rational(2, 1)).eq(end1_y + end2_y));
                    }
                }
            }
        }

        match solver.check() {
            z3::SatResult::Unsat => panic!("unsatisfiable"),
            z3::SatResult::Unknown => panic!("unknown"),
            z3::SatResult::Sat => {
                let model = solver.get_model().unwrap();
                let [x_x, x_y] = &variables["X"];
                let x = model.eval(x_x, true).unwrap().approx_f64();
                let y = model.eval(x_y, true).unwrap().approx_f64();
                format!("{x},{y}")
            }
        }
    }
}

#[cfg(test)]
mod lava_flows {
    use super::*;

    const SAMPLE: &str = include_str!("../examples/day07.txt");

    #[test]
    fn shovel() {
        let p = Puzzle::new(SAMPLE);
        let mut knowledge = HashMap::new();
        p.infer("SHOVEL", &mut knowledge);
        let shovel = knowledge.get("SHOVEL").expect("location of the shovel");
        let part1 = format!("{},{}", shovel[0], shovel[1]);
        assert_eq!(part1, "10185,13797")
    }

    #[test]
    fn z3() {
        let p = Puzzle::new(include_str!("../puzzles/day07.txt"));
        p.to_z3();
    }
}
