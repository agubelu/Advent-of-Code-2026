use crate::etc::{Grid, Point};
use crate::{Solution, SolutionPair};
use itertools::Itertools;
use rustc_hash::{FxHashMap, FxHashSet};
use std::fs::read_to_string;

///////////////////////////////////////////////////////////////////////////////

type Adjacencies = FxHashMap<u16, Vec<u16>>;

static FIXED_LIGHTS: [Point; 3] = [Point::new(47, 30), Point::new(29, 59), Point::new(56, 35)];

pub fn solve() -> SolutionPair {
    let input = read_to_string("input/day06.txt").unwrap();
    let grid = parse_input(&input);

    let sol1 = grid[(grid.width() / 2, grid.height() / 2)];
    let sol2 = find_norm_coordinates(&grid, 2026);

    (Solution::from(sol1), Solution::from(sol2))
}

///////////////////////////////////////////////////////////////////////////////

fn find_norm_coordinates(grid: &Grid<u16>, target: u16) -> String {
    let flips: [fn(Point) -> Point; 3] = [
        |p| Point::new(p.x, p.y),
        |p| Point::new(-p.x, p.y),
        |p| Point::new(p.x, -p.y),
    ];
    let rotations: [fn(Point) -> Point; 4] = [
        |p| Point::new(p.x, p.y),
        |p| Point::new(p.y, -p.x),
        |p| Point::new(-p.x, -p.y),
        |p| Point::new(-p.y, p.x),
    ];

    let p1 = grid.find(&1).unwrap();
    let p2 = grid.find(&2).unwrap();
    let p3 = grid.find(&3).unwrap();
    let p_target = grid.find(&target).unwrap();

    let v12_expected = FIXED_LIGHTS[1] - FIXED_LIGHTS[0];
    let v13_expected = FIXED_LIGHTS[2] - FIXED_LIGHTS[0];
    let v12_actual = p2 - p1;
    let v13_actual = p3 - p1;

    for (flip, rotation) in flips.iter().cartesian_product(rotations) {
        let f = |p| flip(rotation(p));
        if f(v12_actual) == v12_expected && f(v13_actual) == v13_expected {
            let pos = FIXED_LIGHTS[0] + f(p_target - p1);
            return format!("{},{}", pos.x, pos.y);
        }
    }

    unreachable!()
}

fn parse_input(input: &str) -> Grid<u16> {
    let adjacencies = build_adjacencies(input);
    let n_nodes = adjacencies.len();
    let side = n_nodes.isqrt();
    assert!(side * side == n_nodes);

    // Find a corner to start building the grid
    let corner = *adjacencies
        .keys()
        .find(|x| adjacencies[x].len() == 2)
        .unwrap();
    let next = adjacencies[&corner][0];
    let mut grid_vec = Vec::with_capacity(n_nodes);
    let mut processed = FxHashSet::default();

    grid_vec.push(corner);
    grid_vec.push(next);
    processed.extend([corner, next]);

    while processed.len() < n_nodes {
        let next_ix = find_next_grid_item(&adjacencies, &processed, &grid_vec, side);
        grid_vec.push(next_ix);
        processed.insert(next_ix);
    }

    Grid::from_data(side, side, grid_vec)
}

fn find_next_grid_item(
    adjs: &Adjacencies,
    processed: &FxHashSet<u16>,
    grid_vec: &[u16],
    side: usize,
) -> u16 {
    let i = grid_vec.len();
    let (t, b, l, r) = (
        i / side == 0,
        i / side == side - 1,
        i % side == 0,
        i % side == side - 1,
    );

    let required_edge_count = match (t as u8) + (b as u8) + (l as u8) + (r as u8) {
        0 => 4,
        1 => 3,
        2 => 2,
        _ => unreachable!(),
    };

    let neighbors = match (t, l) {
        (true, _) => vec![grid_vec[i - 1]], // top row, neighbors only to the left
        (_, true) => vec![grid_vec[i - side]], // left col, neighbors only on top
        _ => vec![grid_vec[i - 1], grid_vec[i - side]], // neighbors on both sides
    };

    let mut common_neighbors = adjs[&neighbors[0]].clone();
    for other in &neighbors[1..] {
        common_neighbors.retain(|x| adjs[other].contains(x));
    }

    // Find an unused common neighbor with the right edge count, there should only be one
    common_neighbors
        .into_iter()
        .filter(|node| adjs[node].len() == required_edge_count && !processed.contains(node))
        .exactly_one()
        .unwrap()
}

fn build_adjacencies(input: &str) -> Adjacencies {
    let mut adjs = Adjacencies::default();
    for (from, to) in input.lines().flat_map(parse_line_edges) {
        add_adjacency(&mut adjs, (from, to));
        add_adjacency(&mut adjs, (to, from));
    }
    adjs
}

fn parse_line_edges(line: &str) -> impl Iterator<Item = (u16, u16)> {
    let (l, r) = line.split_once('-').unwrap();
    let left: u16 = l.parse().unwrap();
    r.split(',').map(move |x| (left, x.parse::<u16>().unwrap()))
}

fn add_adjacency(adjs: &mut Adjacencies, (from, to): (u16, u16)) {
    let ls1 = adjs.entry(from).or_insert(vec![]);
    if !ls1.contains(&to) {
        ls1.push(to);
    }
}
