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

pub fn solve() -> SolutionPair {
    let input = read_to_string("input/day09.txt").unwrap();
    let mut grid = Grid::map_from_str(&input, Tile::from_char);

    restore_grid(&mut grid);
    let sol1 = grid_score(&grid);

    find_closed_loop(&mut grid);
    let sol2 = grid_score(&grid);

    (Solution::from(sol1), Solution::from(sol2))
}

///////////////////////////////////////////////////////////////////////////////

fn restore_grid(grid: &mut Grid<Tile>) {
    let mut changed = true;
    let grid_points = grid.enumerate().map(|x| x.0).collect_vec();

    while changed {
        changed = false;
        for &point in &grid_points {
            if grid[point] == Missing
                && let [restored] = candidate_tiles(grid, point).as_slice()
            {
                grid[point] = *restored;
                changed = true;
            }
        }
    }
}

fn find_closed_loop(grid: &mut Grid<Tile>) {
    let n_pipes = grid.size() - grid.find_all(&Block).count();
    find_closed_loop_rec(grid, 0, n_pipes);
}

fn find_closed_loop_rec(grid: &mut Grid<Tile>, ix: usize, n_pipes: usize) -> bool {
    // Base conditions
    if ix == grid.size() {
        return is_single_loop(grid, n_pipes, None) == Yes;
    }

    let point = grid.coords(ix);
    if grid[point] != Missing {
        return find_closed_loop_rec(grid, ix + 1, n_pipes);
    }

    // Check possible candidates
    for candidate in candidate_tiles(grid, point) {
        grid[point] = candidate;
        // Ensure we didn't just create a mini-loop
        if is_single_loop(grid, n_pipes, Some(point)) != No
            && find_closed_loop_rec(grid, ix + 1, n_pipes)
        {
            return true;
        }
        grid[point] = Missing;
    }

    false
}

fn is_single_loop(grid: &Grid<Tile>, n_pipes: usize, start_pos: Option<Point>) -> Connects {
    // Yes => single closed loop, No => smaller closed loop, Unknown => incomplete
    let start = if let Some(start_p) = start_pos {
        start_p
    } else {
        // start from the first non-block
        grid.find_filter(|&tile| tile != Block).unwrap()
    };

    let mut pos = start;
    let mut prev = Point::new(-1, -1); // placeholder
    let mut visited = 0;

    loop {
        let next_pair = match grid[pos] {
            Vertical => [pos.up(), pos.down()],
            Horizontal => [pos.left(), pos.right()],
            UpLeft => [pos.up(), pos.left()],
            UpRight => [pos.up(), pos.right()],
            DownLeft => [pos.down(), pos.left()],
            DownRight => [pos.down(), pos.right()],
            Missing => return Unknown,
            Block => unreachable!(),
        };

        visited += 1;
        let next = if next_pair[0] == prev {
            next_pair[1]
        } else {
            next_pair[0]
        };
        if next == start {
            break; // loop completed
        }
        prev = pos;
        pos = next;
    }

    if visited == n_pipes { Yes } else { No }
}

fn candidate_tiles(grid: &Grid<Tile>, point: Point) -> Vec<Tile> {
    let (top, bottom, left, right) = (
        grid.get_or(point.up(), Block).connects(Down),
        grid.get_or(point.down(), Block).connects(Top),
        grid.get_or(point.left(), Block).connects(Right),
        grid.get_or(point.right(), Block).connects(Left),
    );

    let mut candidates = vec![Horizontal, Vertical, DownLeft, DownRight, UpLeft, UpRight];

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
            (Vertical, Top) => Yes,
            (Vertical, Down) => Yes,
            (Vertical, Left) => No,
            (Vertical, Right) => No,
            (Horizontal, Top) => No,
            (Horizontal, Down) => No,
            (Horizontal, Left) => Yes,
            (Horizontal, Right) => Yes,
            (UpLeft, Top) => Yes,
            (UpLeft, Down) => No,
            (UpLeft, Left) => Yes,
            (UpLeft, Right) => No,
            (UpRight, Top) => Yes,
            (UpRight, Down) => No,
            (UpRight, Left) => No,
            (UpRight, Right) => Yes,
            (DownLeft, Top) => No,
            (DownLeft, Down) => Yes,
            (DownLeft, Left) => Yes,
            (DownLeft, Right) => No,
            (DownRight, Top) => No,
            (DownRight, Down) => Yes,
            (DownRight, Left) => No,
            (DownRight, Right) => Yes,
        }
    }
}
