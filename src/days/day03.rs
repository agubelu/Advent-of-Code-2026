use crate::etc::{Grid, Point};
use crate::{Solution, SolutionPair};
use itertools::Itertools;
use rayon::prelude::*;
use std::fs::read_to_string;

///////////////////////////////////////////////////////////////////////////////

pub fn solve() -> SolutionPair {
    let input = read_to_string("input/day03.txt").unwrap();
    let grid = Grid::from_str(&input);

    let sol1 = count_squares(&grid, false);
    let sol2 = count_squares(&grid, true);

    (Solution::from(sol1), Solution::from(sol2))
}

///////////////////////////////////////////////////////////////////////////////

fn count_squares(grid: &Grid<char>, diagonals: bool) -> usize {
    let positions = grid.find_all(&'#').collect_vec();
    positions
        .into_par_iter()
        .flat_map_iter(|p1| {
            corner_candidates(grid, p1, diagonals)
                .into_iter()
                .map(move |p2| (p1, p2))
        })
        .filter(|&(p1, p2)| makes_square(grid, p1, p2))
        .count()
}

fn makes_square(grid: &Grid<char>, p1: Point, p2: Point) -> bool {
    let normal: Point = (p1.y - p2.y, p2.x - p1.x).into();
    let (p3, p4) = (p1 + normal, p2 + normal);
    (grid.get_or_dot(p3), grid.get_or_dot(p4)) == ('#', '#')
}

fn corner_candidates(grid: &Grid<char>, pos: Point, diagonals: bool) -> Vec<Point> {
    // Points where x > pos.x and y >= pos.y and grid has #
    let max_y = if diagonals {
        grid.height() as i32
    } else {
        pos.y + 1
    };
    (pos.x + 1..grid.width() as i32)
        .flat_map(move |x| (pos.y..max_y).map(move |y| Point::new(x, y)))
        .filter(|&p| grid[p] == '#')
        .collect_vec()
}
