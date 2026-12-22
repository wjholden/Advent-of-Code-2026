use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use nalgebra::{DMatrix, Matrix4};
use ordered_float::OrderedFloat;

use crate::{
    Solver,
    day12::Room::{Mundane, Recursive},
};

#[derive(PartialEq, Eq, Hash)]
enum Room {
    Recursive(char),
    Mundane(char),
}

const ENTRANCES: [Direction; 4] = [
    Direction::North,
    Direction::South,
    Direction::West,
    Direction::East,
];

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Direction {
    North,
    South,
    West,
    East,
}

impl Direction {
    fn index(&self) -> usize {
        match self {
            Direction::North => 0,
            Direction::South => 1,
            Direction::West => 2,
            Direction::East => 3,
        }
    }

    fn coordinate(&self) -> (usize, usize) {
        match self {
            Direction::North => (0, 9),
            Direction::South => (18, 9),
            Direction::West => (9, 0),
            Direction::East => (9, 18),
        }
    }

    fn to(src: &(usize, usize), dst: &(usize, usize)) -> Self {
        assert!((src.0 == dst.0 || src.1 == dst.1) && !(src.0 == dst.0 && src.1 == dst.1));
        if src.0 < dst.0 {
            Direction::South
        } else if src.0 > dst.0 {
            Direction::North
        } else if src.1 < dst.1 {
            Direction::East
        } else if src.1 > dst.1 {
            Direction::West
        } else {
            unreachable!()
        }
    }

    fn opposite(&self) -> Self {
        match self {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
            Direction::East => Direction::West,
        }
    }

    fn as_signed_pair(&self) -> (isize, isize) {
        match self {
            Direction::North => (-1, 0),
            Direction::South => (1, 0),
            Direction::West => (0, -1),
            Direction::East => (0, 1),
        }
    }
}

pub struct Puzzle {
    rooms: HashMap<Room, DMatrix<char>>,
    distances: HashMap<char, Matrix4<f64>>,
}

impl Solver<f64, String> for Puzzle {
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

        let mut distances = HashMap::new();
        for (room, m) in rooms.iter() {
            let Mundane(r) = room else {
                // I tried to filter on Mundane(_) variants in the iterator, but the compiler
                // doesn't realize that this results in an irrefutable pattern.
                continue;
            };
            let mut d = Matrix4::from_element(f64::INFINITY);
            for (i, u) in ENTRANCES.iter().enumerate() {
                let delta = bfs_distance(u.coordinate(), m);
                for (j, v) in ENTRANCES.iter().enumerate() {
                    if let Some(&d_uv) = delta.get(&v.coordinate()) {
                        d[(i, j)] = d_uv as f64;
                    }
                }
            }
            distances.insert(*r, d);
        }

        Self { rooms, distances }
    }

    fn solve(&self) -> (f64, String) {
        (
            // self.navigate(0, 'T', Direction::West, Direction::East),
            self.navigate2(),
            String::from("Merry Christmas!"),
        )
    }
}

impl Puzzle {
    #[deprecated]
    fn navigate(&self, depth: usize, board: char, src: Direction, dst: Direction) -> f64 {
        assert_ne!(src, dst);

        println!("At depth {depth}, explore {board} from {src:?} to {dst:?}");

        // Base case.
        if depth == 0 {
            println!("base case");
            let i = src.index();
            let j = dst.index();
            println!("{}", self.distances[&board]);
            dbg![i, j];
            return self.distances[&board][(i, j)];
        }

        println!("recursive case");
        let mut path_record = Vec::new();

        // Recursive case.
        let mut distance = 0.0;
        let mundane = &self.rooms[&Mundane(board)];
        let recursive = &self.rooms[&Recursive(board)];
        let path = bfs_path(src.coordinate(), dst.coordinate(), mundane);
        let mut din = src;
        let mut dout = src;
        let mut it = path.iter().enumerate().peekable();
        // Can't use a for loop here because it takes exclusive ownership of the iterator.
        while let Some((i, u)) = it.next() {
            if i > 0 {
                din = dout.opposite();
            }
            dout = if let Some((_, v)) = it.peek() {
                Direction::to(u, v)
            } else {
                dst
            };
            let child = recursive[*u];
            let child_distance = self.navigate(depth - 1, child, din, dout);
            assert!(child_distance.is_finite());
            distance += child_distance;
            path_record.push((child, child_distance));
        }
        println!("Recursive path: {path_record:?}");
        distance
    }

    fn navigate2(&self) -> f64 {
        let rooms: Vec<_> = self.distances.keys().cloned().collect();
        let mut d: HashMap<_, _> = rooms
            .iter()
            .map(|r| ((*r, 0), self.distances[r].clone()))
            .collect();

        for depth in 1..8 {
            for &r in rooms.iter() {
                let recursive_room = &self.rooms[&Recursive(r)];
                let room_dist = dijkstra(recursive_room, depth, &d);
                d.insert((r, depth), room_dist);
            }
        }

        let t_recursive_room = &self.rooms[&Recursive('T')];
        let t_outer_dist = dijkstra(t_recursive_room, 8, &d);
        t_outer_dist[(Direction::West.index(), Direction::East.index())]
    }
}

fn dijkstra(
    recursive_room: &DMatrix<char>,
    depth: usize,
    lower: &HashMap<(char, usize), Matrix4<f64>>,
) -> Matrix4<f64> {
    let mut result = Matrix4::from_element(f64::INFINITY);
    for entrance in ENTRANCES {
        let mut queue = BinaryHeap::new();
        let starting_position = entrance.coordinate();
        let starting_direction = entrance.opposite();
        queue.push(Reverse((
            OrderedFloat(0.0_f64),
            starting_position,
            starting_direction,
        )));
        let mut d = DMatrix::from_element(19, 19, f64::INFINITY);

        // You would think this would get initialized as a zero, but I think we need to leave it as an infinity
        // because we're going to include the weight of that starting tile.
        // d[starting_position] = 0.0;

        while let Some(Reverse((OrderedFloat(dist), (row, col), d_in))) = queue.pop() {
            assert!(dist.is_finite());
            if dist < d[(row, col)] {
                d[(row, col)] = dist;
            }
            for d_out in ENTRANCES {
                if d_out == d_in {
                    continue;
                }
                let Some(&c) = recursive_room.get((row, col)) else {
                    continue;
                };
                let weight = lower[&(c, depth - 1)][(d_in.index(), d_out.index())];
                if !weight.is_finite() {
                    continue;
                }
                let (dr, dc) = d_out.as_signed_pair();
                let next_position = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
                if d.get(next_position).is_none() {
                    continue; // we went out of bounds
                }
                queue.push(Reverse((
                    OrderedFloat(dist + weight),
                    next_position,
                    d_out.opposite(),
                )));
            }
        }

        for v in ENTRANCES {
            result[(entrance.index(), v.index())] = d[v.coordinate()];
        }
    }
    result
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
    d
}

#[deprecated]
fn bfs_path(src: (usize, usize), dst: (usize, usize), m: &DMatrix<char>) -> Vec<(usize, usize)> {
    let mut parent = HashMap::new();
    let mut frontier = VecDeque::from([src]);
    while let Some(position) = frontier.pop_front() {
        let (row, col) = position;
        for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let new_position = (row.wrapping_add_signed(dr), col.wrapping_add_signed(dc));
            match m.get(new_position) {
                Some('.') => {
                    if !parent.contains_key(&new_position) {
                        parent.insert(new_position, position);
                        frontier.push_back(new_position);
                    }
                    if new_position == dst {
                        break;
                    }
                }
                None | Some('#') => continue,
                _ => unreachable!(),
            }
        }
    }
    let mut path = vec![dst];
    while let Some(tail) = path.last()
        && *tail != src
    {
        path.push(parent[tail]);
    }
    path.reverse();
    path
}

#[cfg(test)]
mod unfathomable_workshop {
    use super::*;

    // const SAMPLE: &str = include_str!("../examples/day12.txt");
    const PUZZLE: &str = include_str!("../puzzles/day12.txt");

    #[test]
    fn all_rooms_same_size() {
        let p = Puzzle::new(PUZZLE);
        for room in p.rooms.values() {
            assert_eq!(room.shape(), (19, 19));
        }
    }

    #[test]
    fn all_mundane_same_entrances() {
        let p = Puzzle::new(PUZZLE);
        // let e = entrances(p.nrows, p.ncols);
        for (_, mundane_room) in p
            .rooms
            .iter()
            .filter(|(k, _)| matches!(k, Room::Mundane(_)))
        {
            for entrance in ENTRANCES {
                assert_eq!(mundane_room[entrance.coordinate()], '.');
            }
        }
    }

    #[test]
    fn mundane_distances() {
        let p = Puzzle::new(PUZZLE);
        for (room, mundane_room) in p
            .rooms
            .iter()
            .filter(|(k, _)| matches!(k, Room::Mundane(_)))
        {
            let label = match room {
                Mundane(label) | Recursive(label) => label,
            };
            println!("Room {}:", label);
            for entrance in ENTRANCES {
                for (exit, d) in bfs_distance(entrance.coordinate(), mundane_room) {
                    println!(
                        "Distance from {:?} to {exit:?} is {d}.",
                        entrance.coordinate()
                    );
                }
            }
        }

        for (r, m) in p.distances {
            println!("Room {r}:{m}")
        }
    }

    #[test]
    fn recursive_path() {
        let p = Puzzle::new(PUZZLE);
        let room = 'T';
        let mundane_t = &p.rooms[&Mundane(room)];
        let recursive_t = &p.rooms[&Recursive(room)];
        println!("Room {room}:");
        println!("{mundane_t}");
        println!("{recursive_t}");
        let path = bfs_path((9, 0), (9, 18), mundane_t);
        let mut masked = DMatrix::from_element(19, 19, ' ');
        for p in path {
            masked[p] = recursive_t[p];
        }
        println!("{masked}");
        println!("Distances for {room}: {}", p.distances[&room]);
    }

    // /// This doomed approach is from a misunderstanding of the problem.
    // #[test]
    // fn just_solve() {
    //     let p = Puzzle::new(PUZZLE);
    //     p.navigate(8, 'T', Direction::West, Direction::East);
    // }
}
