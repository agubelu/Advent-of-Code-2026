use crate::{Solution, SolutionPair};
use itertools::Itertools;
use std::fs::read_to_string;
use std::iter::{once, repeat_n};

///////////////////////////////////////////////////////////////////////////////

static SEQ: &str = "roygbv";

pub fn solve() -> SolutionPair {
    let input = read_to_string("input/day02.txt").unwrap();
    let instr1 = parse_input(&input);
    let instr2 = rearrange(&instr1);

    let sol1 = simulate(&instr1);
    let sol2 = simulate(&instr2);

    (Solution::from(sol1), Solution::from(sol2))
}

fn simulate(instr: &[i32]) -> usize {
    instr.iter().copied().tuple_windows().map(distance).sum()
}

fn rearrange(instr: &[i32]) -> Vec<i32> {
    let counts = instr.iter().counts();
    [0, 5, 4, 3, 2, 1]
        .iter()
        .flat_map(|x| repeat_n(*x, *counts.get(x).unwrap_or(&0)))
        .collect_vec()
}

fn distance((from, to): (i32, i32)) -> usize {
    let diff = to - from;
    if diff == 0 {
        SEQ.len()
    } else {
        diff.rem_euclid(SEQ.len() as i32) as usize
    }
}

fn parse_input(input: &str) -> Vec<i32> {
    once('r')
        .chain(input.trim().chars()) // start at red
        .map(|ch| SEQ.find(ch).unwrap() as i32)
        .collect_vec()
}
