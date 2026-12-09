use crate::etc::{Grid, Point};
use crate::{Solution, SolutionPair};
use itertools::Itertools;
use std::fs::read_to_string;
use {Connects::*, Direction::*, Tile::*};

///////////////////////////////////////////////////////////////////////////////

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Tile {
    Block,
    Missing,
    Vertical,
    Horizontal,
    UpLeft,
    UpRight,
    DownLeft,
    DownRight,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Connects {
    Yes,
    No,
    Unknown,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Direction {
    Top,
    Down,
    Left,
    Right,
}

///////////////////////////////////////////////////////////////////////////////

struct TileGrid {
    grid: Grid<Tile>,
    n_pipes: usize,
}

pub fn solve() -> SolutionPair {
    let input = read_to_string("input/day09.txt").unwrap();

    let mut grid = Grid::map_from_str(&input, Tile::from_char);
    let n_pipes = grid.size() - grid.find_all(&Block).count();
    let mut tile_grid = TileGrid { grid, n_pipes };

    resolve_tiles(&mut tile_grid, false);
    let sol1 = grid_score(&tile_grid.grid);

    resolve_tiles(&mut tile_grid, true);
    find_closed_loop(&mut tile_grid);
    let sol2 = grid_score(&tile_grid.grid);

    (Solution::from(sol1), Solution::from(sol2))
}

///////////////////////////////////////////////////////////////////////////////

fn resolve_tiles(data: &mut TileGrid, smarter: bool) {
    let mut changed = true;
    let missing_tiles = data
        .grid
        .enumerate()
        .filter(|x| *x.1 == Missing)
        .map(|x| x.0)
        .collect_vec();

    while changed {
        changed = false;
        for &point in &missing_tiles {
            if data.grid[point] == Missing
                && let Some(resolved) = tile_resolver(data, point, smarter)
            {
                data.grid[point] = resolved;
                changed = true;
            }
        }
    }
}

fn tile_resolver(data: &mut TileGrid, pos: Point, smarter: bool) -> Option<Tile> {
    match *candidate_tiles(&data.grid, pos).as_slice() {
        [one] => Some(one),
        [a, b] if smarter => {
            if forces_small_loop(data, pos, a) {
                Some(b)
            } else if forces_small_loop(data, pos, b) {
                Some(a)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn forces_small_loop(data: &mut TileGrid, start: Point, tile: Tile) -> bool {
    // try placing tile in start, check if a loop is forced
    data.grid[start] = tile;
    let mut looped = true;
    let mut prev = start;
    let mut pos = next_point(&data.grid, start, start);
    let mut walked = 1;

    while pos != start {
        walked += 1;
        let next_tile = data.grid[pos];
        if next_tile != Missing {
            (prev, pos) = (pos, next_point(&data.grid, pos, prev));
        } else {
            let candidates = candidate_tiles(&data.grid, pos);
            if candidates.len() > 1 {
                looped = false;
                break;
            } else if candidates.len() == 1 {
                data.grid[pos] = candidates[0];
                (prev, pos) = (pos, next_point(&data.grid, pos, prev));
                data.grid[prev] = Missing;
            } else {
                break; // reached an unsolvable position
            }
        }
    }

    data.grid[start] = Missing;
    looped && walked < data.n_pipes
}

///////////////////////////////////////////////////////////////////////////////

fn find_closed_loop(data: &mut TileGrid) {
    let start = data
        .grid
        .find_filter(|tile| !matches!(tile, Missing | Block))
        .unwrap();
    let next = next_point(&data.grid, start, Point::new(-1, -1));
    assert!(find_closed_loop_rec(data, next, start, start, 1));
}

fn find_closed_loop_rec(
    data: &mut TileGrid,
    pos: Point,
    prev: Point,
    start: Point,
    total: usize,
) -> bool {
    assert!(data.grid[pos] != Block);
    if pos == start {
        // We have looped, only accept it if it's the big global loop
        return total == data.n_pipes;
    }

    if data.grid[pos] != Missing {
        // Only one way to go
        let next = next_point(&data.grid, pos, prev);
        return find_closed_loop_rec(data, next, pos, start, total + 1);
    }

    for candidate in candidate_tiles(&data.grid, pos) {
        data.grid[pos] = candidate;
        let next = next_point(&data.grid, pos, prev);
        if find_closed_loop_rec(data, next, pos, start, total + 1) {
            return true;
        }
    }

    // backtrack
    data.grid[pos] = Missing;
    false
}

///////////////////////////////////////////////////////////////////////////////

fn next_point(grid: &Grid<Tile>, pos: Point, prev: Point) -> Point {
    let next_pair = match grid[pos] {
        Vertical => [pos.up(), pos.down()],
        Horizontal => [pos.left(), pos.right()],
        UpLeft => [pos.up(), pos.left()],
        UpRight => [pos.up(), pos.right()],
        DownLeft => [pos.down(), pos.left()],
        DownRight => [pos.down(), pos.right()],
        Missing | Block => unreachable!(),
    };
    if next_pair[0] == prev {
        next_pair[1]
    } else {
        next_pair[0]
    }
}

fn candidate_tiles(grid: &Grid<Tile>, point: Point) -> Vec<Tile> {
    let connections = [
        grid.get_or(point.up(), Block).connects(Down),
        grid.get_or(point.down(), Block).connects(Top),
        grid.get_or(point.left(), Block).connects(Right),
        grid.get_or(point.right(), Block).connects(Left),
    ];

    let n_yes = connections.iter().filter(|&x| *x == Yes).count();
    let n_no = connections.iter().filter(|&x| *x == No).count();

    if n_yes >= 3 || n_no >= 3 {
        return vec![]; // no possible tiles match this
    }

    let mut candidates = vec![Horizontal, Vertical, DownLeft, DownRight, UpLeft, UpRight];
    let [top, bottom, left, right] = connections;
    if top != Unknown {
        candidates.retain(|t| t.connects(Top) == top);
    }
    if bottom != Unknown {
        candidates.retain(|t| t.connects(Down) == bottom);
    }
    if left != Unknown {
        candidates.retain(|t| t.connects(Left) == left);
    }
    if right != Unknown {
        candidates.retain(|t| t.connects(Right) == right);
    }

    candidates
}

fn grid_score(grid: &Grid<Tile>) -> u64 {
    grid.enumerate()
        .map(|(p, ch)| {
            let ms = match ch {
                Vertical => 2,
                Horizontal => 3,
                DownRight => 5,
                DownLeft => 7,
                UpRight => 11,
                UpLeft => 13,
                _ => 0,
            };
            let pos_factor = 1 + (p.y as u64) + 1000 * (p.x as u64);
            ms * pos_factor
        })
        .sum()
}

///////////////////////////////////////////////////////////////////////////////

impl Tile {
    fn from_char(ch: char) -> Self {
        match ch {
            '#' => Block,
            '.' => Missing,
            '|' => Vertical,
            '-' => Horizontal,
            'F' => DownRight,
            '7' => DownLeft,
            'L' => UpRight,
            'J' => UpLeft,
            _ => unreachable!(),
        }
    }

    fn connects(&self, dir: Direction) -> Connects {
        match (self, dir) {
            (Block, _) => No,
            (Missing, _) => Unknown,
            (Vertical, Top | Down) => Yes,
            (Vertical, _) => No,
            (Horizontal, Left | Right) => Yes,
            (Horizontal, _) => No,
            (UpLeft, Top | Left) => Yes,
            (UpLeft, _) => No,
            (UpRight, Top | Right) => Yes,
            (UpRight, _) => No,
            (DownLeft, Down | Left) => Yes,
            (DownLeft, _) => No,
            (DownRight, Down | Right) => Yes,
            (DownRight, _) => No,
        }
    }
}
