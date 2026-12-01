use crate::{Solution, SolutionPair};
use counter::Counter;
use std::fs::read_to_string;

///////////////////////////////////////////////////////////////////////////////

pub fn solve() -> SolutionPair {
    let counts = read_to_string("input/day01.txt")
        .unwrap()
        .lines()
        .map(|x| x.parse::<u32>().unwrap())
        .collect::<Counter<_>>();

    let ordered: Vec<u32> = counts.most_common().iter().map(|x| x.0).collect();
    let sol1: u32 = ordered.iter().take(3).product();
    let sol2: u32 = ordered.iter().rev().take(3).product();

    (Solution::from(sol1), Solution::from(sol2))
}
