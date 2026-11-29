use std::fmt::Display;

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
