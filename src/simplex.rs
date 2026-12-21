use crate::matrix::Matrix;
use crate::rational::Rational;
use crate::solution::Solution;
use crate::tableau::Tableau;
use anyhow::{Context, Result, ensure};

/// Maximize cᵀx subject to Ax = b and x ≥ 0.
#[derive(Clone, Debug)]
pub struct LinearProgram {
    pub m: usize,
    pub n: usize,
    pub a: Matrix,
    pub b: Vec<Rational>,
    pub c: Vec<Rational>,
}

pub fn parse_lp(text: &str) -> Result<LinearProgram> {
    let mut lines = text.lines();
    let n: usize = lines
        .next()
        .context("missing n")?
        .trim()
        .parse()
        .context("invalid n")?;
    let m: usize = lines
        .next()
        .context("missing m")?
        .trim()
        .parse()
        .context("invalid m")?;

    let c: Vec<Rational> = lines
        .next()
        .context("missing objective row")?
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .context("invalid objective coefficient")?;
    ensure!(c.len() == n, "objective row must contain {n} coefficients");

    // Grow with the input instead of allocating from unverified dimensions.
    let mut data = Vec::new();
    let mut b = Vec::new();
    for row in 1..=m {
        let line = lines
            .next()
            .with_context(|| format!("missing constraint row {row}"))?;
        let mut entries = line.split_whitespace();
        let rhs = entries
            .next_back()
            .with_context(|| format!("missing RHS in row {row}"))?;
        let start = data.len();
        for entry in entries {
            data.push(
                entry
                    .parse()
                    .with_context(|| format!("invalid coefficient in row {row}"))?,
            );
        }
        ensure!(
            data.len() - start == n,
            "row {row} must contain {n} coefficients + RHS"
        );
        b.push(
            rhs.parse()
                .with_context(|| format!("invalid RHS in row {row}"))?,
        );
    }
    ensure!(
        lines.all(|line| line.trim().is_empty()),
        "unexpected data after {m} constraints"
    );

    let a = Matrix {
        rows: m,
        cols: n,
        data,
    };
    Ok(LinearProgram { m, n, a, b, c })
}

pub struct SimplexSolver {
    lp: LinearProgram,
}

impl SimplexSolver {
    pub fn new(lp: LinearProgram) -> Self {
        Self { lp }
    }

    pub fn solve(&self) -> Result<Solution> {
        let lp = &self.lp;
        ensure!(
            lp.a.rows == lp.m
                && lp.a.cols == lp.n
                && lp.m.checked_mul(lp.n) == Some(lp.a.data.len())
                && lp.b.len() == lp.m
                && lp.c.len() == lp.n,
            "inconsistent linear program dimensions"
        );

        let mut tableau = Tableau::from_lp(lp);
        match tableau.phase1() {
            Ok(()) => Ok(tableau.phase2(&lp.c)),
            Err(solution) => Ok(solution),
        }
    }
}
