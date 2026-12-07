use std::collections::HashMap;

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

pub struct Puzzle(HashMap<String, Instruction>);

impl Solver<String, String> for Puzzle {
    fn new(input: &str) -> Self {
        let mut instructions = HashMap::new();
        for line in input.trim().lines() {
            let tokens: Vec<_> = line.split([' ', ',']).collect();
            let location = tokens[0].to_owned();
            if tokens.contains(&"at") {
                let x = tokens[3].parse().expect("x in an 'at' instruction");
                let y = tokens[4].parse().expect("y in an 'at' instruction");
                instructions.insert(
                    location,
                    Instruction::At {
                        point: Point2::new(x, y),
                    },
                );
            } else if tokens.contains(&"from") {
                let other = tokens[5].to_owned();
                let dx = tokens[2].parse().expect("dx in a 'from' instruction");
                let dy = tokens[3].parse().expect("dy in a 'from' instruction");
                let distance = Translation2::new(dx, dy);
                instructions.insert(location, Instruction::From { other, distance });
            } else if tokens.contains(&"between") {
                let end1 = tokens[3].to_owned();
                let end2: String = tokens[5].to_owned();
                instructions.insert(location, Instruction::Between { end1, end2 });
            } else {
                panic!("this line does not contain a recognized instruction: {line}");
            }
        }
        Self(instructions)
    }

    fn solve(&self) -> (String, String) {
        let mut knowledge = HashMap::new();

        self.infer("SHOVEL", &mut knowledge);
        let shovel = knowledge.get("SHOVEL").expect("location of the shovel");
        let part1 = format!("{},{}", shovel[0], shovel[1]);

        self.infer("X", &mut knowledge);
        let x = knowledge.get("X").expect("location of the x");
        let part2 = format!("{},{}", x[0], x[1]);
        (part1, part2)
    }
}

impl Puzzle {
    fn infer(&self, need: &str, knowledge: &mut HashMap<String, Point2<isize>>) {
        if knowledge.contains_key(need) {
            return;
        }
        let point = match self.0.get(need) {
            Some(Instruction::At { point }) => point.clone(),
            Some(Instruction::Between { end1, end2 }) => {
                self.infer(end1, knowledge);
                self.infer(end2, knowledge);
                let p1 = knowledge[end1];
                let p2 = knowledge[end2];
                let x = (p1.x + p2.x) / 2;
                let y = (p1.y + p2.y) / 2;
                Point2::new(x, y)
            }
            Some(Instruction::From { distance, other }) => {
                self.infer(other, knowledge);
                distance.transform_point(&knowledge[other])
            }
            None => panic!("we need {need}, but it isn't in the instructions"),
        };
        knowledge.insert(need.to_owned(), point);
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
}
