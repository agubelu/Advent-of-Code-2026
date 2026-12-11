use crate::{Solution, SolutionPair};
use itertools::Itertools;
use sscanf::{FromScanf, sscanf};
use std::cmp::{max, min};
use std::fmt::Debug;
use std::fs::read_to_string;
use {Condition::*, Operation::*};

///////////////////////////////////////////////////////////////////////////////

#[derive(Debug, Copy, Clone, FromScanf)]
enum Operation {
    #[sscanf("acc = acc + {0}")]
    Add(i64),
    #[sscanf("acc = {0} - acc")]
    Sub(i64),
}

#[derive(Debug, Copy, Clone, FromScanf)]
enum Condition {
    #[sscanf("acc > {0}")]
    Greater(i64),
    #[sscanf("acc < {0}")]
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
        intervals = intervals
            .into_iter()
            .flat_map(|i| new_intervals(&i, instr))
            .collect();
        intervals = merge_intervals(intervals);
    }

    intervals.iter().map(|x| x.len()).sum()
}

fn new_intervals(target: &Interval, instr: &Instr) -> Vec<Interval> {
    let mut solutions = vec![];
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
        let (op, cond) = if let Some((l, r)) = line.split_once(" if ") {
            (
                sscanf!(l, "{Operation}").unwrap(),
                Some(sscanf!(r, "{Condition}").unwrap()),
            )
        } else {
            (sscanf!(line, "{Operation}").unwrap(), None)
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
    pub fn new(start: i64, end: i64) -> Self {
        assert!(start <= end);
        Self { start, end }
    }

    pub fn intersects(&self, other: &Self) -> bool {
        (self.start >= other.start && self.start <= other.end)
            || (self.end >= other.start && self.end <= other.end)
    }

    pub fn can_be_merged(&self, other: &Self) -> bool {
        (self.start >= other.start && self.start <= other.end)
            || (self.end >= other.start && self.end <= other.end)
            || self.end == (other.start - 1)
            || self.start == (other.end + 1)
    }

    pub fn union(&self, other: &Self) -> Self {
        Self::new(min(self.start, other.start), max(self.end, other.end))
    }

    pub fn intersection(&self, other: &Self) -> Self {
        Self::new(max(self.start, other.start), min(self.end, other.end))
    }

    pub fn difference(&self, other: &Self) -> Option<Self> {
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

    pub fn len(&self) -> i64 {
        self.end - self.start + 1
    }
}
