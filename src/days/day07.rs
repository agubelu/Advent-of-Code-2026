use crate::{Solution, SolutionPair};
use sscanf::{FromScanf, sscanf};
use std::fs::read_to_string;
use z3::ast::Real;
use z3::{Model, SatResult, Solver};

///////////////////////////////////////////////////////////////////////////////

#[derive(FromScanf)]
enum Hint<'a> {
    #[sscanf("is at {x},{y}")]
    Exact { x: i32, y: i32 },
    #[sscanf("is {x},{y} from {from}")]
    Relative { x: i32, y: i32, from: &'a str },
    #[sscanf("is between {from} and {to}")]
    Between { from: &'a str, to: &'a str },
}

///////////////////////////////////////////////////////////////////////////////

pub fn solve() -> SolutionPair {
    let input = read_to_string("input/day07.txt").unwrap();
    let solver = build_model(&input);

    assert!(solver.check() == SatResult::Sat);
    let model = solver.get_model().unwrap();

    let sol1 = position_of("SHOVEL", &model);
    let sol2 = position_of("X", &model);

    (Solution::from(sol1), Solution::from(sol2))
}

fn position_of(name: &str, model: &Model) -> String {
    let (x_var, y_var) = get_vars(name);
    let x = model.eval(&x_var, true).unwrap().approx(1);
    let y = model.eval(&y_var, true).unwrap().approx(1);
    format!("{x},{y}")
}

///////////////////////////////////////////////////////////////////////////////

fn build_model(input: &str) -> Solver {
    let solver = Solver::new();

    for line in input.lines() {
        let (ident, rest) = line.split_once(' ').unwrap();
        let hint = sscanf!(rest, "{Hint}").unwrap();
        let (x_var, y_var) = get_vars(ident);

        match hint {
            Hint::Exact { x, y } => {
                let x_real = Real::from_rational(x as i64, 1);
                let y_real = Real::from_rational(y as i64, 1);
                solver.assert(x_var.eq(x_real));
                solver.assert(y_var.eq(y_real));
            }
            Hint::Relative { x, y, from } => {
                let (from_x, from_y) = get_vars(from);
                let x_real = Real::from_rational(x as i64, 1);
                let y_real = Real::from_rational(y as i64, 1);
                solver.assert((&from_x + x_real).eq(x_var));
                solver.assert((&from_y + y_real).eq(y_var));
            }
            Hint::Between { from, to } => {
                let (from_x, from_y) = get_vars(from);
                let (to_x, to_y) = get_vars(to);
                solver.assert((&x_var - &from_x).eq(&to_x - &x_var));
                solver.assert((&y_var - &from_y).eq(&to_y - &y_var));
            }
        }
    }

    solver
}

fn get_vars(name: &str) -> (Real, Real) {
    let name_x = format!("{name}_x");
    let name_y = format!("{name}_y");
    (
        Real::new_const(name_x.as_str()),
        Real::new_const(name_y.as_str()),
    )
}
