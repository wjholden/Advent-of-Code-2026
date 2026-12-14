// We start in T.
// Our BFS proves that in T we can only move left to right.

use std::collections::{HashMap, VecDeque};

use nalgebra::DMatrix;

use crate::{
    Solver,
    day12::Room::{Mundane, Recursive},
};

#[derive(PartialEq, Eq, Hash)]
enum Room {
    Recursive(char),
    Mundane(char),
}

impl Room {
    fn label(&self) -> char {
        match self {
            Recursive(c) | Mundane(c) => *c,
        }
    }
}

pub struct Puzzle {
    rooms: HashMap<Room, DMatrix<char>>,
    nrows: usize,
    ncols: usize,
}

impl Solver<usize, String> for Puzzle {
    fn new(input: &str) -> Self {
        let mut rooms = HashMap::new();
        let mut it = input.trim().split("\n\n").into_iter().peekable();
        let parse = |s: &str| -> DMatrix<char> {
            let rows = s.lines().count();
            let cols = s.lines().next().unwrap().len();
            DMatrix::from_row_iterator(rows, cols, s.chars().filter(|c| !c.is_whitespace()))
        };
        while it.peek().is_some() {
            let room = it.next().unwrap().trim();
            let label = room.chars().into_iter().nth(6).unwrap();
            let recursive = parse(it.next().unwrap());
            let mundane = parse(it.next().unwrap());
            rooms.insert(Room::Recursive(label), recursive);
            rooms.insert(Room::Mundane(label), mundane);
        }
        let (nrows, ncols) = rooms.values().next().unwrap().shape();
        Self {
            rooms,
            nrows,
            ncols,
        }
    }

    fn solve(&self) -> (usize, String) {
        (0, String::from("Merry Christmas!"))
    }
}

impl Puzzle {
    // My intuition with this puzzle is that the distances are all the same,
    // so the recursive thing doesn't actually matter.
}

fn entrances(nrows: usize, ncols: usize) -> [(usize, usize); 4] {
    [
        (0, ncols / 2),
        (nrows / 2, 0),
        (nrows - 1, ncols / 2),
        (nrows / 2, ncols - 1),
    ]
}

fn bfs_distance(start: (usize, usize), m: &DMatrix<char>) -> HashMap<(usize, usize), usize> {
    let initial = [(start, 0)];
    let mut d = HashMap::from(initial);
    let mut frontier = VecDeque::from(initial);
    while let Some(((row, col), distance)) = frontier.pop_front() {
        for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let new_position = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
            let new_distance = distance + 1;
            match m.get(new_position) {
                Some('.') => {
                    if d.contains_key(&new_position) {
                        continue;
                    }
                    d.insert(new_position, new_distance);
                    frontier.push_back((new_position, new_distance));
                }
                None | Some('#') => continue,
                Some(other) => panic!("unexpected character {other} in mundane matrix"),
            }
        }
    }
    // println!("{d:?}");
    let e = entrances(m.nrows(), m.ncols());
    d.retain(|k, _| e.contains(k));
    d
}

#[cfg(test)]
mod unfathomable_workshop {
    use super::*;

    const PUZZLE: &str = include_str!("../puzzles/day12.txt");

    #[test]
    fn test_all_rooms_same_size() {
        let p = Puzzle::new(PUZZLE);
        for room in p.rooms.values() {
            assert_eq!(room.shape(), (p.nrows, p.ncols));
        }
    }

    #[test]
    fn test_all_mundane_same_entrances() {
        let p = Puzzle::new(PUZZLE);
        let e = entrances(p.nrows, p.ncols);
        for (_, mundane_room) in p
            .rooms
            .iter()
            .filter(|(k, _)| matches!(k, Room::Mundane(_)))
        {
            for entrance in e {
                assert_eq!(mundane_room[entrance], '.');
            }
        }
    }

    #[test]
    fn test_mundane_distances() {
        let p = Puzzle::new(PUZZLE);
        for (room, mundane_room) in p
            .rooms
            .iter()
            .filter(|(k, _)| matches!(k, Room::Mundane(_)))
        {
            println!("Room {}:", room.label());
            for entrance in entrances(mundane_room.nrows(), mundane_room.ncols()) {
                for (exit, d) in bfs_distance(entrance, mundane_room) {
                    println!("Distance from {entrance:?} to {exit:?} is {d}.");
                }
            }
        }
    }
}
