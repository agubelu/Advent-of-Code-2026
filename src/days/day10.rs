use crate::etc::{DOUBLE_NEWLINE, Grid, Point};
use crate::{Solution, SolutionPair};
use core::range::Range;
use itertools::Itertools;
use pathfinding::prelude::{astar, dijkstra_reach};
use std::fs::read_to_string;

///////////////////////////////////////////////////////////////////////////////

struct Maze {
    grid: Grid<char>,
    start: Point,
    shelter: Point,
    min_paths: Grid<u32>,
}

struct MazeGroup {
    mazes: Vec<Maze>,
}

const WALL: char = '#';
static DIRECTIONS: [Point; 4] = [
    Point::unit_up(),
    Point::unit_down(),
    Point::unit_left(),
    Point::unit_right(),
];

///////////////////////////////////////////////////////////////////////////////

pub fn solve() -> SolutionPair {
    let input = read_to_string("input/day10.txt").unwrap();
    let mut maze_groups = input
        .split(DOUBLE_NEWLINE)
        .map(parse_maze_group)
        .collect_vec();

    let sol1 = apply_solver(&mut maze_groups, solve_group_p1);
    let sol2 = apply_solver(&mut maze_groups, solve_group_p2);

    (Solution::from(sol1), Solution::from(sol2))
}

fn apply_solver(groups: &mut [MazeGroup], solver: fn(&mut MazeGroup) -> u32) -> u64 {
    groups
        .iter_mut()
        .map(|group| solver(group) as u64)
        .product()
}

///////////////////////////////////////////////////////////////////////////////
// Pathfinding P1

fn solve_group_p1(group: &mut MazeGroup) -> u32 {
    group.mazes.iter_mut().map(solve_maze).sum()
}

fn solve_maze(maze: &mut Maze) -> u32 {
    // Compute minimum paths from the shelter to everywhere else.
    // This resolves P1 and also provides a nice heuristic for P2.
    let reachable = dijkstra_reach(&maze.shelter, |state| neighbors_p1(maze, *state)).collect_vec();
    for state in reachable {
        maze.min_paths[state.node] = state.total_cost;
    }
    maze.min_paths[maze.start]
}

fn neighbors_p1(maze: &Maze, state: Point) -> impl IntoIterator<Item = (Point, u32)> {
    state
        .neighbors()
        .into_iter()
        .filter(move |next| maze.grid.get_or(*next, WALL) != WALL)
        .map(move |next| (next, 1))
}

///////////////////////////////////////////////////////////////////////////////
// Pathfinding P2

fn solve_group_p2(group: &mut MazeGroup) -> u32 {
    let positions = group.mazes.iter().map(|maze| maze.start).collect_vec();
    let goals = group.mazes.iter().map(|maze| maze.shelter).collect_vec();

    astar(
        &positions,
        |state| neighbors_p2(state, &group.mazes),
        |state| heuristic_p2(&group.mazes, state),
        |state| *state == goals,
    )
    .unwrap()
    .1
}

fn neighbors_p2(state: &[Point], mazes: &[Maze]) -> [(Vec<Point>, u32); 4] {
    DIRECTIONS.map(move |dir| {
        let new_positions = state
            .iter()
            .zip(mazes.iter())
            .map(|(pos, maze)| try_advance(*pos, dir, maze))
            .collect_vec();
        (new_positions, 1)
    })
}

fn heuristic_p2(mazes: &[Maze], robots: &[Point]) -> u32 {
    mazes
        .iter()
        .zip(robots.iter())
        .map(|(maze, robot)| maze.min_paths[*robot])
        .max()
        .unwrap()
}

fn try_advance(pos: Point, dir: Point, maze: &Maze) -> Point {
    let next_pos = pos + dir;
    if maze.grid.get_or(next_pos, WALL) == WALL {
        pos
    } else {
        next_pos
    }
}

///////////////////////////////////////////////////////////////////////////////
// Parsing

fn parse_maze_group(input: &str) -> MazeGroup {
    let lines = input.lines().collect_vec();
    let top_left = Point::new(0, 0);
    let bottom_right = Point::new(lines[0].len() as i32 - 1, lines.len() as i32 - 1);
    let mazes = parse_maze_group_rec(&lines, top_left, bottom_right);
    MazeGroup { mazes }
}

fn parse_maze_group_rec(lines: &[&str], top_left: Point, bottom_right: Point) -> Vec<Maze> {
    // Inner bounds excluding the outer walls
    let inner_xs = Range::from(top_left.x as usize + 1..bottom_right.x as usize);
    let inner_ys = Range::from(top_left.y as usize + 1..bottom_right.y as usize);

    // Find inner vertical walls
    for x in inner_xs {
        if lines[inner_ys]
            .iter()
            .all(|line| line.chars().nth(x).unwrap() == WALL)
        {
            let left_region = (top_left, Point::new(x as i32, bottom_right.y));
            let right_region = (Point::new(x as i32, top_left.y), bottom_right);

            let mut res = parse_maze_group_rec(lines, left_region.0, left_region.1);
            res.extend(parse_maze_group_rec(lines, right_region.0, right_region.1));
            return res;
        }
    }

    // Find inner horizontal walls
    for y in inner_ys {
        if lines[y][inner_xs].chars().all(|ch| ch == WALL) {
            let top_region = (top_left, Point::new(bottom_right.x, y as i32));
            let bottom_region = (Point::new(top_left.x, y as i32), bottom_right);

            let mut res = parse_maze_group_rec(lines, top_region.0, top_region.1);
            res.extend(parse_maze_group_rec(
                lines,
                bottom_region.0,
                bottom_region.1,
            ));
            return res;
        }
    }

    // No subdivision, parse the grid in bounds
    vec![parse_maze(lines, top_left, bottom_right)]
}

fn parse_maze(lines: &[&str], top_left: Point, bottom_right: Point) -> Maze {
    let y_range = Range::from(top_left.y as usize..bottom_right.y as usize + 1);
    let x_range = Range::from(top_left.x as usize..bottom_right.x as usize + 1);

    let chars = lines[y_range]
        .iter()
        .flat_map(move |line| line[x_range].chars())
        .collect_vec();

    let width = x_range.end - x_range.start;
    let height = y_range.end - y_range.start;
    let grid = Grid::from_data(width, height, chars);
    let min_paths = Grid::new(width, height, 0);
    let start = grid.find(&'@').unwrap();
    let shelter = grid.find(&'S').unwrap();
    Maze {
        grid,
        start,
        shelter,
        min_paths,
    }
}
