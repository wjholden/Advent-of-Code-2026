use std::{cell::RefCell, collections::HashMap, fmt::Display, hash::Hash};

pub trait Solver<P1: Display = usize, P2: Display = usize> {
    fn new(input: &str) -> Self;
    fn solve(&self) -> (P1, P2);
}

pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;
pub mod day11;
pub mod day12;

/// From 2018. See https://github.com/wjholden/Advent-of-Code-2018/blob/master/src/lib.rs.
pub trait DisjointSet<T> {
    fn new() -> Self;
    fn makeset(&mut self, x: T);
    fn find(&self, x: T) -> T;
    fn union(&mut self, x: T, y: T);
}

pub struct PathCompressedTreeDisjointSet<T> {
    parent: RefCell<HashMap<T, T>>,
}

impl<T> DisjointSet<T> for PathCompressedTreeDisjointSet<T>
where
    T: Hash + Eq + PartialEq + Copy + PartialOrd + Ord,
{
    fn new() -> Self {
        Self {
            parent: RefCell::new(HashMap::default()),
        }
    }

    fn makeset(&mut self, x: T) {
        self.parent.borrow_mut().insert(x, x);
    }

    fn find(&self, x: T) -> T {
        let mut p = self.parent.borrow()[&x];
        if p != x {
            p = self.find(p);
            self.parent.borrow_mut().insert(x, p);
        }
        p
    }

    fn union(&mut self, x: T, y: T) {
        let x_id = self.find(x);
        let y_id = self.find(y);
        if x_id != y_id {
            self.parent.borrow_mut().insert(x_id, y_id);
        }
    }
}
