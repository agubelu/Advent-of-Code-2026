use crate::etc::{DOUBLE_NEWLINE, Grid, Point};
use crate::{Solution, SolutionPair};
use itertools::Itertools;
use pathfinding::prelude::astar;
use rustc_hash::{FxHashMap, FxHashSet};
use std::fs::read_to_string;
use std::hash::Hash;

///////////////////////////////////////////////////////////////////////////////

static DIRECTIONS: [Point; 4] = [
    Point::unit_up(),
    Point::unit_down(),
    Point::unit_left(),
    Point::unit_right(),
];
type GridMap = FxHashMap<Point, Vec<(Point, u64)>>;

struct Maze {
    grid: Grid<char>,
    map: GridMap,
    starts: Vec<Point>,
    shelters: Vec<Point>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct SearchState {
    robots: Vec<Point>, // this vec must stay sorted for different permutations to be considered the same
}

///////////////////////////////////////////////////////////////////////////////

pub fn solve() -> SolutionPair {
    let input = read_to_string("input/day10.txt").unwrap();
    let mazes = input
        .split(DOUBLE_NEWLINE)
        .map(Maze::from_text)
        .collect_vec();

    let sol1: u64 = mazes.iter().map(solve_maze_p1).product();
    let sol2: u64 = mazes.iter().map(solve_maze_p2).product();

    (Solution::from(sol1), Solution::from(sol2))
}

///////////////////////////////////////////////////////////////////////////////
// Pathfinding

fn solve_maze_p1(maze: &Maze) -> u64 {
    let start = SearchState::new(maze.starts.clone());
    astar(
        &start,
        |state| options_p1(maze, state),
        |state| heuristic1(maze, state),
        |state| state.robots == maze.shelters,
    )
    .unwrap()
    .1
}

fn solve_maze_p2(maze: &Maze) -> u64 {
    let start = SearchState::new(maze.starts.clone());
    astar(
        &start,
        |state| options_p2(maze, state),
        |state| heuristic2(maze, state),
        |state| state.robots == maze.shelters,
    )
    .unwrap()
    .1
}

fn options_p1(maze: &Maze, state: &SearchState) -> Vec<(SearchState, u64)> {
    let mut options = vec![];

    for (i, pos) in state.robots.iter().enumerate() {
        if maze.shelters.contains(pos) {
            continue; // Don't move a robot in a shelter
        }
        for &(next_pos, cost) in maze.map.get(pos).unwrap() {
            if !state.robots.contains(&next_pos) {
                options.push((state.move_robot(i, next_pos), cost));
            }
        }
    }

    options
}

fn options_p2(maze: &Maze, state: &SearchState) -> Vec<(SearchState, u64)> {
    let mut options = vec![];

    for dir in DIRECTIONS {
        // This direction can be used if at least one robot can move and none overlap
        let new_positions = state
            .robots
            .iter()
            .map(|pos| {
                let new_pos = pos + dir;
                if maze.grid.get_or(new_pos, '#') == '#' {
                    *pos
                } else {
                    new_pos
                }
            })
            .collect_vec();

        options.push((SearchState::new(new_positions), 1));
    }

    options
}

fn heuristic1(maze: &Maze, state: &SearchState) -> u64 {
    // Minimum amount of moves to get each robot to its closest shelter
    state
        .robots
        .iter()
        .map(|robot| {
            maze.shelters
                .iter()
                .map(|shelter| robot.manhattan_dist(shelter))
                .min()
                .unwrap()
        })
        .sum::<i32>() as u64
}

fn heuristic2(maze: &Maze, state: &SearchState) -> u64 {
    state
        .robots
        .iter()
        .map(|robot| {
            maze.shelters
                .iter()
                .map(|shelter| robot.manhattan_dist(shelter))
                .min()
                .unwrap()
        })
        .max()
        .unwrap() as u64
}

///////////////////////////////////////////////////////////////////////////////
// Grid parsing

fn generate_grid_map(grid: &Grid<char>) -> GridMap {
    // Simplifies a grid maze into a graph of connections,
    // from each node to the next intersection and the travel distance.
    let mut map = GridMap::default();
    let mut explored = FxHashSet::default();
    let robots = grid.find_all(&'@').collect_vec();

    for robot_pos in robots {
        explore_grid(grid, robot_pos, &mut map, &mut explored);
    }

    map
}

fn explore_grid(
    grid: &Grid<char>,
    start: Point,
    map: &mut GridMap,
    explored: &mut FxHashSet<Point>,
) {
    // Walks the grid from an intersection until other intersections are found,
    // then recursively explore those intersections.
    // Robots and shelters are always considered intersections so they have entries in the map.
    explored.insert(start);
    let mut to_explore = vec![];

    for next in next_steps(grid, start, start) {
        // Keep walking this way until we hit a dead end or an intersection
        let (mut pos, mut prev) = (next, start);
        let mut walked = 0;
        loop {
            walked += 1;
            let tile = grid[pos];
            let neighbors = next_steps(grid, pos, prev);

            let is_intersection = neighbors.len() > 1 || matches!(tile, '@' | 'S');
            let is_dead_end = neighbors.is_empty();

            if is_intersection || is_dead_end {
                add_connection(map, start, pos, walked);
                if is_intersection && !explored.contains(&pos) {
                    to_explore.push(pos);
                }
                break;
            }

            // Exactly one neighbor
            (pos, prev) = (neighbors[0], pos);
        }
    }

    for pos in to_explore {
        explore_grid(grid, pos, map, explored);
    }
}

fn add_connection(map: &mut GridMap, from: Point, to: Point, dist: u64) {
    let ls1 = map.entry(from).or_default();
    if !ls1.contains(&(to, dist)) {
        ls1.push((to, dist));
    }

    let ls2 = map.entry(to).or_default();
    if !ls2.contains(&(from, dist)) {
        ls2.push((from, dist));
    }
}

fn next_steps(grid: &Grid<char>, pos: Point, prev_pos: Point) -> Vec<Point> {
    pos.neighbors()
        .into_iter()
        .filter(|&p| p != prev_pos && grid.get_or(p, '#') != '#')
        .collect_vec()
}

///////////////////////////////////////////////////////////////////////////////
// Impls

impl Maze {
    pub fn from_text(input: &str) -> Self {
        let grid = Grid::from_str(input);
        let starts = grid.find_all(&'@').collect_vec();
        let mut shelters = grid.find_all(&'S').collect_vec();
        assert_eq!(starts.len(), shelters.len());

        shelters.sort_unstable(); // so we can compare it to the search state
        let map = generate_grid_map(&grid);

        Self {
            grid,
            map,
            starts,
            shelters,
        }
    }
}

impl SearchState {
    pub fn new(mut robots: Vec<Point>) -> Self {
        robots.sort_unstable();
        Self { robots }
    }

    pub fn move_robot(&self, robot_ix: usize, to: Point) -> Self {
        // Assumes that the move is valid
        let mut new_robots = self.robots.clone();
        new_robots[robot_ix] = to;
        Self::new(new_robots)
    }

    pub fn move_all_robots(&self, dir: Point) -> Self {
        // Assumes that the move is valid
        let new_robots = self.robots.iter().map(|p| p + dir).collect_vec();
        Self::new(new_robots)
    }
}
