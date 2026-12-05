use crate::{Solution, SolutionPair};
use itertools::Itertools;
use std::fs::read_to_string;

///////////////////////////////////////////////////////////////////////////////

pub fn solve() -> SolutionPair {
    let input = read_to_string("input/day04.txt").unwrap();
    let codes = input
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec();
    let big_code = input.chars().filter(|ch| !ch.is_whitespace()).collect_vec();

    let sol1: usize = codes.iter().map(|code| min_code_match(code)).sum();
    let sol2 = min_code_match(&big_code);

    (Solution::from(sol1), Solution::from(sol2))
}

///////////////////////////////////////////////////////////////////////////////

fn min_code_match(code: &[char]) -> usize {
    (1..=code.len()).find(|&n| try_for_n(code, n)).unwrap()
}

fn try_for_n(code: &[char], n: usize) -> bool {
    (0..n).all(|col| check_column(code, col, n))
}

fn check_column(code: &[char], col: usize, n: usize) -> bool {
    let mut instr = '?';
    for &ch in code.iter().skip(col).step_by(n) {
        if instr == '?' {
            instr = ch;
        } else if ch != '?' && ch != instr {
            return false;
        }
    }
    true
}
