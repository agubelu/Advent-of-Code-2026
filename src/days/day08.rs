use crate::{Solution, SolutionPair};
use std::fs::read_to_string;

///////////////////////////////////////////////////////////////////////////////

pub fn solve() -> SolutionPair {
    let input = read_to_string("input/day08.txt").unwrap();
    let (seed, start, length) = parse_input(&input);

    let sol1 = build_password(seed, start, length);
    let sol2 = build_password(seed, start + 100000000000000, length);

    (Solution::from(sol1), Solution::from(sol2))
}

///////////////////////////////////////////////////////////////////////////////

fn build_password(seed: &str, start: usize, length: usize) -> String {
    (start - 1..start + length - 1)
        .map(|i| character_at(seed, i))
        .collect()
}

fn character_at(seed: &str, pos: usize) -> char {
    if pos < seed.len() {
        return seed.chars().nth(pos).unwrap();
    }
    let pos_after_seed = pos - seed.len();
    let bucket_ix = bucket(pos_after_seed);
    let bucket_start = bucket_ix * (bucket_ix + 1) / 2;
    let bucket_pos = pos_after_seed - bucket_start;
    let next_pos = 2 * bucket_ix - bucket_pos;
    character_at(seed, next_pos)
}

// Calculate which bucket a character position lands on, counting after the seed's length
// Uses the fact that each bucket has increasing length, so the bucket N ends at sum(1..N)
// which is N(N+1)/2, so this solves for N(N+1)/2 < pos to find the bucket N.
fn bucket(pos: usize) -> usize {
    let sol = (-1.0 + (1.0 + 8.0 * (pos as f64)).sqrt()) / 2.0;
    sol.floor() as usize
}

fn parse_input(input: &str) -> (&str, usize, usize) {
    let mut lines = input.lines();
    let (_, seed) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, start) = lines.next().unwrap().split_once(": ").unwrap();
    let (_, length) = lines.next().unwrap().split_once(": ").unwrap();
    (seed, start.parse().unwrap(), length.parse().unwrap())
}
