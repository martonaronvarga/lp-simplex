use num_traits::{One, Signed, Zero};

use crate::matrix::Matrix;
use crate::rational::Rational;
use crate::simplex::LinearProgram;
use crate::variable::{VarKind, Variable};

#[derive(Debug)]
pub struct Tableau {
    pub matrix: Matrix,
    pub m: usize,
    pub n: usize,
    pub basis: Vec<Option<usize>>,
    pub variables: Vec<Variable>,
    // Each row is a combination of the original constraints. The last row
    // gives the dual at optimality. During Phase I the artificial columns
    // serve this purpose and this block has zero width.
    pub(crate) transform: Matrix,
}

fn make_var(kind: VarKind) -> Variable {
    let name = match &kind {
        VarKind::Original(j) => format!("x{}", j + 1),
        VarKind::Artificial(i) => format!("a{}", i + 1),
    };
    Variable { kind, name }
}

impl Tableau {
    pub fn from_lp(lp: &LinearProgram) -> Self {
        let (m, n) = (lp.m, lp.n);
        let mut data = Vec::with_capacity((m + 1) * (n + 1));
        for i in 0..m {
            data.extend_from_slice(lp.a.row(i));
            data.push(lp.b[i].clone());
        }
        data.extend_from_slice(&lp.c);
        data.push(Rational::zero());

        Self {
            matrix: Matrix {
                rows: m + 1,
                cols: n + 1,
                data,
            },
            basis: vec![None; m],
            m,
            n,
            variables: (0..n).map(|j| make_var(VarKind::Original(j))).collect(),
            transform: Matrix::new(m + 1, 0),
        }
    }

    pub fn add_artificials(&mut self) -> Vec<usize> {
        let start = self.variables.len();
        self.matrix.insert_zero_columns(start, self.m);
        for i in 0..self.m {
            *self.matrix.index_mut(i, start + i) = Rational::one();
            self.variables.push(make_var(VarKind::Artificial(i)));
        }
        (start..self.variables.len()).collect()
    }

    pub fn strip_artificials(&mut self) {
        if self.variables.len() == self.n {
            return;
        }
        // Artificial columns are appended as an identity block. After pivoting
        // they contain the row operations needed to recover the original dual.
        self.transform = self.matrix.take_columns(self.n..self.variables.len());
        self.variables.truncate(self.n);
        for basic in &mut self.basis {
            if basic.is_some_and(|j| j >= self.n) {
                *basic = None;
            }
        }
    }

    pub fn rhs(&self, row: usize) -> &Rational {
        self.matrix.index(row, self.matrix.cols - 1)
    }

    pub fn objective_value(&self) -> Rational {
        self.rhs(self.m).clone()
    }

    pub fn reduced_cost(&self, j: usize) -> Rational {
        self.matrix.index(self.m, j).clone()
    }

    // A unit basis or a manually chosen pivot can bypass the auxiliary LP.
    pub(crate) fn ensure_transform(&mut self) {
        if self.transform.cols == 0 && self.variables.len() == self.n {
            self.transform = Matrix::new(self.m + 1, self.m);
            for i in 0..self.m {
                *self.transform.index_mut(i, i) = Rational::one();
            }
        }
    }

    pub fn pivot(&mut self, row: usize, col: usize) {
        self.ensure_transform();
        self.matrix.pivot(row, col, &mut self.transform);
        self.basis[row] = Some(col);
    }

    // Bland's rule chooses the first improving column and breaks ratio ties
    // by the index of the leaving variable, then by row.
    pub fn entering_variable(&self) -> Option<usize> {
        self.matrix.row(self.m)[..self.variables.len()]
            .iter()
            .position(Signed::is_negative)
    }

    pub fn leaving_row(&self, col: usize) -> Option<usize> {
        (0..self.m)
            .filter_map(|i| {
                let a = self.matrix.index(i, col);
                if !a.is_positive() {
                    return None;
                }
                let rhs = self.rhs(i);
                let ratio = if rhs.is_zero() || a.is_one() {
                    rhs.clone()
                } else {
                    rhs / a
                };
                Some((ratio, self.basis[i], i))
            })
            .min()
            .map(|(_, _, i)| i)
    }

    /// Canonicalize the objective (-c, 0) and return the entering column
    /// if no leaving row exists.
    pub(crate) fn optimize(&mut self) -> Result<(), usize> {
        for (row, basic) in self.basis.iter().enumerate() {
            let col = basic.expect("simplex requires a complete basis");
            self.matrix.eliminate(self.m, row, col, &mut self.transform);
        }
        while let Some(col) = self.entering_variable() {
            let row = self.leaving_row(col).ok_or(col)?;
            self.pivot(row, col);
        }
        Ok(())
    }

    pub fn pretty_print(&self) {
        print!("\n   |");
        for var in &self.variables {
            print!("{:>6} |", var.name);
        }
        println!("{:>6} |", "RHS");
        println!("---+{}", "-------+".repeat(self.matrix.cols));
        for i in 0..self.matrix.rows {
            let label = if i == self.m {
                "Obj"
            } else {
                self.basis[i]
                    .map(|j| self.variables[j].name.as_str())
                    .unwrap_or("-")
            };
            print!("{label:>3}|");
            for value in self.matrix.row(i) {
                print!("{value:>6} |");
            }
            println!();
        }
    }
}
