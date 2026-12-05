use crate::{Solution, SolutionPair};
use itertools::Itertools;
use rustc_hash::FxHashSet;
use sscanf::{FromScanf, sscanf};
use std::fs::read_to_string;

///////////////////////////////////////////////////////////////////////////////

#[derive(Copy, Clone, Debug, FromScanf)]
enum Button<'a> {
    #[sscanf("[{0}]")]
    Append(u32),
    #[sscanf("[*{0}]")]
    Multiply(u32),
    #[sscanf("[/{0}]")]
    Divide(u32),
    #[sscanf("[{0}->{1}]")]
    Replace(&'a str, &'a str),
    #[sscanf("[oct]")]
    Octal,
    #[sscanf("[bksp]")]
    Backspace,
}

pub fn solve() -> SolutionPair {
    let input = read_to_string("input/day05.txt").unwrap();
    let buttons = input
        .split_whitespace()
        .map(|x| sscanf!(x, "{Button}").unwrap())
        .collect_vec();

    let sol1 = infinite_search(&buttons, Some(3));
    let sol2 = infinite_search(&buttons, None);

    (Solution::from(sol1), Solution::from(sol2))
}

///////////////////////////////////////////////////////////////////////////////

fn infinite_search(buttons: &[Button], max_depth: Option<usize>) -> u32 {
    let mut explored = FxHashSet::default();
    dfs(buttons, 0, 0, &mut explored, max_depth);
    explored.iter().sum()
}

fn dfs(
    buttons: &[Button],
    val: u32,
    depth: usize,
    explored: &mut FxHashSet<u32>,
    max_depth: Option<usize>,
) {
    if max_depth.is_none() && explored.contains(&val) {
        return;
    }
    explored.insert(val);
    if depth == max_depth.unwrap_or(usize::MAX) {
        return;
    }

    for button in buttons {
        let new_val = button.apply(val);
        if new_val != val && new_val <= 9999 {
            dfs(buttons, new_val, depth + 1, explored, max_depth);
        }
    }
}

///////////////////////////////////////////////////////////////////////////////

impl Button<'_> {
    fn apply(&self, val: u32) -> u32 {
        match self {
            Self::Append(x) => val * 10 + x,
            Self::Multiply(x) => val * x,
            Self::Divide(x) => val / x,
            Self::Replace(a, b) => val.to_string().replace(a, b).parse().unwrap(),
            Self::Octal => format!("{val:o}").parse().unwrap(),
            Self::Backspace => val / 10,
        }
    }
}
