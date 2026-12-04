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
    let mut chunks = code.chunks(n);
    let mut head = chunks.next().unwrap().iter().copied().collect_vec();

    for chunk in chunks {
        if let Some(matched) = match_instructions(&head, chunk) {
            head = matched;
        } else {
            return false;
        }
    }

    true
}

fn match_instructions(source: &[char], target: &[char]) -> Option<Vec<char>> {
    // Checks whether source instructions can be matched against target,
    // returns the most generic form of source that matches target if so
    let mut matched = vec![];

    for (s, t) in source.iter().zip(target.iter()) {
        match (s, t) {
            (_, '?') => matched.push(*s),
            ('?', _) => matched.push(*t),
            (a, b) if a == b => matched.push(*a),
            _ => return None, // color mismatch
        }
    }

    Some(matched)
}
