use crate::etc::consts::{DOUBLE_NEWLINE, TRIPLE_NEWLINE};
use crate::etc::{Grid, Point};
use crate::{Solution, SolutionPair};

use itertools::Itertools;
use pathfinding::prelude::{astar, dijkstra};
use rustc_hash::FxHashMap;

use std::fs::read_to_string;
use std::hash::Hash;

use Side::*;

///////////////////////////////////////////////////////////////////////////////

#[derive(Debug)]
struct Room {
    recursive: Grid<char>,
    mundane: Grid<char>,
    connections: [Point; 4], // top, left, bottom, right
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Side {
    Top = 0,
    Left = 1,
    Bottom = 2,
    Right = 3,
}

#[derive(Debug, Copy, Clone)]
struct SearchState {
    current: Point,
    target: (Point, Side),
    incoming_side: Side,
    rec_level: usize,
    finished: bool,
}

type RoomMap = FxHashMap<char, Room>;
type CostMemory = FxHashMap<(char, (Side, Side), usize), Option<u64>>;

pub fn solve() -> SolutionPair {
    let input = read_to_string("input/day12.txt").unwrap();
    let room_map = parse_rooms(&input);
    let mut memory = CostMemory::default();

    let sol1 = travel_cost(&room_map, &mut memory, 'T', Left, Right, 9).unwrap();
    let sol2 = "⭐";

    (Solution::from(sol1), Solution::from(sol2))
}

///////////////////////////////////////////////////////////////////////////////

fn travel_cost(
    rooms: &RoomMap,
    memory: &mut CostMemory,
    room: char,
    from_side: Side,
    to_side: Side,
    rec_level: usize,
) -> Option<u64> {
    let sides_ordered = if from_side < to_side {
        (from_side, to_side)
    } else {
        (to_side, from_side)
    };
    let key = (room, sides_ordered, rec_level);

    if let Some(&cached) = memory.get(&key) {
        return cached;
    }

    let cost = if rec_level == 0 {
        traverse_mundane_room(&rooms[&room], from_side, to_side)
    } else {
        traverse_recursive_room(rooms, memory, &rooms[&room], from_side, to_side, rec_level)
    };

    memory.insert(key, cost);
    cost
}

fn traverse_recursive_room(
    rooms: &RoomMap,
    memory: &mut CostMemory,
    room: &Room,
    from_side: Side,
    to_side: Side,
    rec_level: usize,
) -> Option<u64> {
    let grid = &room.recursive;
    let (from, to) = room_connections(room, from_side, to_side);

    let start = SearchState {
        current: from,
        target: (to, to_side),
        incoming_side: from_side,
        rec_level,
        finished: false,
    };

    let sol = dijkstra(
        &start,
        |state| rec_neighbors(rooms, memory, grid, state),
        |&state| state.finished,
    );

    // Add the steps required to transition between rooms.
    // -2 because the last room appears twice, and the number of transitions is rooms - 1.
    sol.map(|(path, cost)| cost - 2 + path.len() as u64)
}

fn rec_neighbors(
    rooms: &RoomMap,
    memory: &mut CostMemory,
    grid: &Grid<char>,
    state: &SearchState,
) -> Vec<(SearchState, u64)> {
    // If we're in the target node, exit through the desired side
    let current_room = grid[state.current];

    if state.current == state.target.0 {
        let (current_side, exit_side) = (state.incoming_side, state.target.1);
        let cost = travel_cost(
            rooms,
            memory,
            current_room,
            current_side,
            exit_side,
            state.rec_level - 1,
        )
        .unwrap();
        let done_state = SearchState {
            finished: true,
            ..*state
        };
        return vec![(done_state, cost)];
    }

    // Otherwise, move to available neighbors
    let neighbor_dirs = state.incoming_side.neighbors().into_iter();
    let next_positions = neighbor_dirs.map(|(out_side, dir)| (out_side, dir + state.current));
    let in_bounds = next_positions.filter(|&(_, new_pos)| grid.get_or(new_pos, '#') != '#');
    let with_cost = in_bounds.filter_map(|(out_side, new_pos)| {
        let cost = travel_cost(
            rooms,
            memory,
            current_room,
            state.incoming_side,
            out_side,
            state.rec_level - 1,
        );
        cost.map(|cost| {
            let new_state = SearchState {
                current: new_pos,
                incoming_side: out_side.flip(),
                ..*state
            };
            (new_state, cost)
        })
    });

    with_cost.collect_vec()
}

fn traverse_mundane_room(room: &Room, from_side: Side, to_side: Side) -> Option<u64> {
    let grid = &room.mundane;
    let (from, to) = room_connections(room, from_side, to_side);

    astar(
        &from,
        |&point| {
            point
                .neighbors()
                .iter()
                .filter(|&p| grid.get_or(*p, '#') == '.')
                .map(|&p| (p, 1))
                .collect_vec()
        },
        |&point| point.manhattan_dist(&to) as u64,
        |&point| point == to,
    )
    .map(|(_, cost)| cost)
}

const fn room_connections(room: &Room, from_side: Side, to_side: Side) -> (Point, Point) {
    (
        room.connections[from_side as usize],
        room.connections[to_side as usize],
    )
}

///////////////////////////////////////////////////////////////////////////////

fn parse_rooms(input: &str) -> RoomMap {
    input
        .split(TRIPLE_NEWLINE)
        .map(|chunk| {
            let (title, rec, mun) = chunk.split(DOUBLE_NEWLINE).collect_tuple().unwrap();
            let ident = title.chars().nth(6).unwrap();
            let recursive = Grid::from_str(rec);
            let mundane = Grid::from_str(mun);

            assert!(recursive.width() == mundane.width() && recursive.height() == mundane.height());
            let (w, h) = (recursive.width(), recursive.height());

            let entries: [Point; 4] = [
                // top, left, bottom, right
                (w / 2, 0).into(),
                (0, h / 2).into(),
                (w / 2, h - 1).into(),
                (w - 1, h / 2).into(),
            ];

            (
                ident,
                Room {
                    recursive,
                    mundane,
                    connections: entries,
                },
            )
        })
        .collect()
}

///////////////////////////////////////////////////////////////////////////////

impl Side {
    pub const fn neighbors(&self) -> [(Side, Point); 3] {
        match self {
            Top => [
                (Bottom, Point::unit_down()),
                (Left, Point::unit_left()),
                (Right, Point::unit_right()),
            ],
            Bottom => [
                (Top, Point::unit_up()),
                (Left, Point::unit_left()),
                (Right, Point::unit_right()),
            ],
            Left => [
                (Bottom, Point::unit_down()),
                (Top, Point::unit_up()),
                (Right, Point::unit_right()),
            ],
            Right => [
                (Bottom, Point::unit_down()),
                (Left, Point::unit_left()),
                (Top, Point::unit_up()),
            ],
        }
    }

    pub const fn flip(&self) -> Self {
        match self {
            Top => Bottom,
            Bottom => Top,
            Left => Right,
            Right => Left,
        }
    }
}

impl PartialEq for SearchState {
    fn eq(&self, other: &Self) -> bool {
        self.current == other.current && self.finished == other.finished
    }
}

impl Eq for SearchState {}

impl Hash for SearchState {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.current.hash(state);
        self.finished.hash(state);
    }
}
