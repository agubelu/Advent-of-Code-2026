use crate::{Solution, SolutionPair};
use itertools::Itertools;
use std::cmp::{max, min};
use std::fs::read_to_string;
use {Condition::*, Operation::*};

///////////////////////////////////////////////////////////////////////////////

#[derive(Debug, Copy, Clone)]
enum Operation {
    Add(i64),
    Sub(i64),
}

#[derive(Debug, Copy, Clone)]
enum Condition {
    Greater(i64),
    Less(i64),
}

#[derive(Debug, Copy, Clone)]
struct Instr {
    op: Operation,
    cond: Option<Condition>,
}

#[derive(Copy, Clone)]
struct Interval {
    start: i64,
    end: i64,
}

///////////////////////////////////////////////////////////////////////////////

pub fn solve() -> SolutionPair {
    let input = read_to_string("input/day11.txt").unwrap();
    let instructions = input.lines().map(Instr::from_line).collect_vec();

    let sol1 = instructions
        .iter()
        .fold(2026, |acc, instr| instr.apply(acc));
    let sol2 = solve_p2(&instructions, 2026);

    (Solution::from(sol1), Solution::from(sol2))
}

///////////////////////////////////////////////////////////////////////////////

fn solve_p2(instructions: &[Instr], target: i64) -> i64 {
    let mut intervals = vec![Interval::new(target, target)];

    for instr in instructions.iter().rev() {
        let mut next_intervals = Vec::with_capacity(2 * intervals.len());
        next_intervals.extend(intervals.into_iter().flat_map(|i| new_intervals(&i, instr)));
        intervals = merge_intervals(next_intervals);
    }

    intervals.iter().map(|x| x.len()).sum()
}

fn new_intervals(target: &Interval, instr: &Instr) -> Vec<Interval> {
    let mut solutions = Vec::with_capacity(2);
    let solution_interval = match instr.op {
        Add(x) => Interval::new(target.start - x, target.end - x),
        Sub(x) => Interval::new(x - target.end, x - target.start),
    };

    if let Some(cond) = instr.cond {
        let condition_interval = match cond {
            Greater(x) => Interval::new(x + 1, i64::MAX),
            Less(x) => Interval::new(i64::MIN, x - 1),
        };

        // Add solutions inside the condition interval
        if solution_interval.intersects(&condition_interval) {
            solutions.push(solution_interval.intersection(&condition_interval));
        }
        // Add targets outside the condition interval
        if let Some(target_outside_condition) = target.difference(&condition_interval) {
            solutions.push(target_outside_condition);
        }
    } else {
        solutions.push(solution_interval);
    }

    solutions
}

fn merge_intervals(mut intervals: Vec<Interval>) -> Vec<Interval> {
    intervals.sort_by_key(|x| x.start);
    let mut merged = vec![intervals[0]];

    for interval in intervals {
        let last = merged.last_mut().unwrap();
        if interval.can_be_merged(last) {
            *last = interval.union(last);
        } else {
            merged.push(interval);
        }
    }

    merged
}

///////////////////////////////////////////////////////////////////////////////

impl Instr {
    pub fn from_line(line: &str) -> Self {
        let mut tokens = line.split(' ').skip(2);
        let mut cond = None;

        let (l, c, r) = tokens.next_tuple().unwrap();
        let op = match c {
            "+" => Add(r.parse().unwrap()),
            "-" => Sub(l.parse().unwrap()),
            _ => unreachable!(),
        };

        if let Some((l, r)) = tokens.skip(2).next_tuple() {
            cond = Some(match l {
                ">" => Greater(r.parse().unwrap()),
                "<" => Less(r.parse().unwrap()),
                _ => unreachable!(),
            });
        };

        Self { op, cond }
    }

    pub fn apply(&self, acc: i64) -> i64 {
        let cond = match self.cond {
            Some(Greater(x)) => acc > x,
            Some(Less(x)) => acc < x,
            None => true,
        };

        let new_val = match self.op {
            Add(x) => acc + x,
            Sub(x) => x - acc,
        };

        if cond { new_val } else { acc }
    }
}

impl Interval {
    pub const fn new(start: i64, end: i64) -> Self {
        assert!(start <= end);
        Self { start, end }
    }

    pub const fn intersects(&self, other: &Self) -> bool {
        (self.start >= other.start && self.start <= other.end)
            || (self.end >= other.start && self.end <= other.end)
    }

    pub const fn can_be_merged(&self, other: &Self) -> bool {
        self.intersects(other) || self.end == (other.start - 1) || self.start == (other.end + 1)
    }

    pub fn union(&self, other: &Self) -> Self {
        Self::new(min(self.start, other.start), max(self.end, other.end))
    }

    pub fn intersection(&self, other: &Self) -> Self {
        Self::new(max(self.start, other.start), min(self.end, other.end))
    }

    pub const fn difference(&self, other: &Self) -> Option<Self> {
        // removes other from self. Other will always be a half-infinite range so only 0 or 1 results are possible.
        if other.start > self.end || other.end < self.start {
            Some(*self)
        } else if other.start <= self.start && other.end >= self.end {
            None
        } else if other.end >= self.start && other.end <= self.end {
            Some(Interval::new(other.end + 1, self.end)) // left overlap
        } else if other.start >= self.start && other.start <= self.end {
            Some(Interval::new(self.start, other.start - 1)) // right overlap
        } else {
            unreachable!()
        }
    }

    pub const fn len(&self) -> i64 {
        self.end - self.start + 1
    }
}
