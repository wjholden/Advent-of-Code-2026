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

// impl<T: PartialEq> PathCompressedTreeDisjointSet<T> {
//     fn is_connected(&self) -> bool {
//         let m = self.parent.borrow();
//         let mut it = m.values();
//         let first = it.next().unwrap();
//         for rest in it {
//             if *first != *rest {
//                 return false;
//             }
//         }
//         true
//     }
// }
