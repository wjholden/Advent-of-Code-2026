use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
};

use nalgebra::{Point2, Translation2};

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

impl<'a> Instruction {
    fn neighbors(&'a self) -> (Option<&'a str>, Option<&'a str>) {
        match self {
            Instruction::At { .. } => (None, None),
            Instruction::From { other, .. } => (Some(other), None),
            Instruction::Between { end1, end2 } => (Some(end1), Some(end2)),
        }
    }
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
            // vertices.insert(location.to_owned());
            // match instruction {
            //     Instruction::At { .. } => (),
            //     Instruction::From { ref other, .. } => {
            //         vertices.insert(other.clone());
            //     }
            //     Instruction::Between { ref end1, ref end2 } => {
            //         vertices.insert(end1.clone());
            //         vertices.insert(end2.clone());
            //     }
            // }
            instructions
                .entry(location.to_owned())
                .or_insert(Vec::new())
                .push(instruction);
            // instructions.insert(location.to_owned(), instruction);
        }
        Self(instructions)
    }

    fn solve(&self) -> (String, String) {
        let mut knowledge = HashMap::new();
        self.imply(&mut knowledge);
        self.infer("SHOVEL", &mut knowledge);
        let shovel = knowledge.get("SHOVEL").expect("location of the shovel");
        let part1 = format!("{},{}", shovel[0], shovel[1]);

        // self.infer("X", &mut knowledge);
        // let x = knowledge.get("X").expect("location of the x");
        // let part2 = format!("{},{}", x[0], x[1]);
        (part1, String::default())
    }
}

impl<'a> Puzzle {
    fn imply(&self, knowledge: &mut KnowledgeBase) {
        for (location, instructions) in self.0.iter() {
            for instruction in instructions {
                match instruction {
                    Instruction::At { point } => {
                        knowledge.insert(location.clone(), *point);
                    }
                    Instruction::From { .. } | Instruction::Between { .. } => continue,
                }
            }
        }

        let mut changes = true;
        while changes {
            println!("changes!");
            changes = false;
            for (location, instructions) in self.0.iter() {
                for instruction in instructions {
                    match instruction {
                        Instruction::At { .. } => continue,
                        Instruction::From { distance, other } => {
                            match (
                                knowledge.contains_key(location),
                                knowledge.contains_key(other),
                            ) {
                                (true, true) | (false, false) => continue,
                                (true, false) => {
                                    let neg_distance = Translation2::new(-distance.x, -distance.y);
                                    let point = neg_distance.transform_point(&knowledge[location]);
                                    knowledge.insert(other.clone(), point);
                                    changes = true;
                                }
                                (false, true) => {
                                    // We would have gotten this from ordinary inference.
                                    let point = distance.transform_point(&knowledge[other]);
                                    knowledge.insert(location.clone(), point);
                                    changes = true;
                                }
                            }
                        }
                        Instruction::Between { end1, end2 } => {
                            if !knowledge.contains_key(location)
                                && let Some(p1) = knowledge.get(end1)
                                && let Some(p2) = knowledge.get(end2)
                            {
                                let x = (p1.x + p2.x) / 2;
                                let y = (p1.y + p2.y) / 2;
                                let point = Point2::new(x, y);
                                knowledge.insert(location.clone(), point);
                                changes = true;
                            }
                        }
                    }
                }
            }
        }
    }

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
                return true;
            }
        }
        false
    }

    fn to_z3(&self) {
        let domain = self.bfs("X");

        println!("from z3 import *");
        println!("solver = z3.Solver()");

        for variable in domain.iter() {
            println!("{variable}_x = z3.Int('{variable}_x')");
            println!("{variable}_y = z3.Int('{variable}_y')");
        }

        for variable in domain.iter() {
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

    fn to_minizinc(&self) {
        let domain = self.bfs("X");
        for variable in domain.iter() {
            println!("var int: {variable}_x;");
            println!("var int: {variable}_y;");
        }
        for variable in domain.iter() {
            if let Some(instructions) = self.0.get(variable) {
                for instruction in instructions.iter() {
                    match instruction {
                        Instruction::At { point } => {
                            println!("constraint {variable}_x == {};", point.x);
                            println!("constraint {variable}_y == {};", point.y);
                        }
                        Instruction::From { distance, other } => {
                            println!("constraint {variable}_x == {other}_x + {};", distance.x);
                            println!("constraint {variable}_y == {other}_y + {};", distance.y);
                        }
                        Instruction::Between { end1, end2 } => {
                            println!("constraint {variable}_x == ({end1}_x + {end2}_x)/2;");
                            println!("constraint {variable}_y == ({end1}_y + {end2}_x)/2;");
                        }
                    }
                }
            }
        }
        println!("solve satisfy;");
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

    fn bfs(&self, start: &str) -> HashSet<String> {
        let mut component = HashSet::from([start.to_owned()]);
        let mut frontier = VecDeque::from([start]);
        let edges = self.edges();
        while let Some(u) = frontier.pop_front() {
            if let Some(adj) = edges.get(u) {
                for &v in adj {
                    if component.insert(v.to_owned()) {
                        frontier.push_back(v);
                    }
                }
            }
        }

        // println!("{:?}", self.0.keys());

        component
    }

    // fn find_x(&self, knowledge: &KnowledgeBase) {
    //     println!("x1,y1,x2,y2,slope");
    //     for (location, point) in knowledge.iter() {
    //         println!("{},{}", point.x, point.y);

    //         match self.0.get(location) {
    //             Some(Instruction::Between { end1, end2 }) => {
    //                 let p1 = knowledge[end1];
    //                 let p2 = knowledge[end2];
    //                 let slope = (p2.y - p1.y) as f64 / (p2.x - p1.x) as f64;
    //                 println!("{},{},{},{},{slope}", p1.x, p1.y, p2.x, p2.y);
    //             }
    //             Some(Instruction::From { other, .. }) => {
    //                 let p1 = point;
    //                 let p2 = knowledge[other];
    //                 let slope = (p2.y - p1.y) as f64 / (p2.x - p1.x) as f64;
    //                 println!("{},{},{},{},{slope}", p1.x, p1.y, p2.x, p2.y);
    //             }
    //             Some(Instruction::At { .. }) | None => (),
    //         }
    //     }
    // }
}

impl Display for Puzzle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let x_subset = self.bfs("X");
        writeln!(f, "digraph {{")?;
        for (location, instructions) in self.0.iter() {
            if !x_subset.contains(location) {
                continue;
            }
            for instruction in instructions {
                match instruction {
                    Instruction::At { point } => {
                        writeln!(f, "\t\"{}\" -> \"({},{})\";", location, point.x, point.y)?;
                    }
                    Instruction::From { other, .. } => {
                        writeln!(f, "\t\"{}\" -> \"{}\";", location, other)?;
                    }
                    Instruction::Between { end1, end2 } => {
                        writeln!(f, "\t\"{}\" -> \"{}\";", location, end1)?;
                        writeln!(f, "\t\"{}\" -> \"{}\";", location, end2)?;
                    }
                }
            }
        }
        writeln!(f, "}}")?;
        Ok(())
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
    fn plot() {
        let p = Puzzle::new(include_str!("../puzzles/day07.txt"));
        println!("{p}");
        let mut knowledge = HashMap::new();
        p.imply(&mut knowledge);
        p.infer("SHOVEL", &mut knowledge);
        // p.find_x(&knowledge);
    }

    #[test]
    fn z3() {
        let p = Puzzle::new(include_str!("../puzzles/day07.txt"));
        p.to_z3();
    }

    #[test]
    fn minizinc() {
        let p = Puzzle::new(include_str!("../puzzles/day07.txt"));
        p.to_minizinc();
    }

    #[test]
    fn x_bfs() {
        let p = Puzzle::new(include_str!("../puzzles/day07.txt"));
        println!("{:?}", p.bfs("X"));
    }
}
