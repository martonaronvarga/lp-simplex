use crate::{rational::Rational, solution::Solution, tableau::Tableau};
use num_traits::{One, Signed, Zero};

impl Tableau {
    /// Find a feasible basis by maximizing the negative sum of artificials.
    pub fn phase1(&mut self) -> Result<(), Solution> {
        let mut flipped = Vec::new();
        for row in 0..self.m {
            if self.rhs(row).is_negative() {
                flipped.push(row);
                for value in self.matrix.row_mut(row) {
                    if !value.is_zero() {
                        *value = -value.clone();
                    }
                }
            }
        }

        if self.find_unit_basis() {
            self.matrix.row_mut(self.m).fill(Rational::zero());
            self.ensure_transform();
        } else {
            self.solve_auxiliary_problem()?;
        }

        // Express the row operations in terms of the original, unflipped rows.
        for col in flipped {
            for row in 0..self.m {
                let value = self.transform.index_mut(row, col);
                if !value.is_zero() {
                    *value = -value.clone();
                }
            }
        }
        Ok(())
    }

    // Slack variables often supply a complete feasible basis for free.
    fn find_unit_basis(&mut self) -> bool {
        if self.n < self.m {
            return false;
        }
        self.basis.fill(None);
        for col in 0..self.n {
            let mut rows = (0..self.m).filter(|&i| !self.matrix.index(i, col).is_zero());
            if let Some(row) = rows.next()
                && self.basis[row].is_none()
                && self.matrix.index(row, col).is_one()
                && rows.next().is_none()
            {
                self.basis[row] = Some(col);
            }
        }
        self.basis.iter().all(Option::is_some)
    }

    fn solve_auxiliary_problem(&mut self) -> Result<(), Solution> {
        let artificials = self.add_artificials();
        let objective = self.matrix.row_mut(self.m);
        objective.fill(Rational::zero());
        for (row, col) in artificials.into_iter().enumerate() {
            self.basis[row] = Some(col);
            objective[col] = Rational::one();
        }
        self.optimize().map_err(|_| Solution::Infeasible)?;
        if !self.rhs(self.m).is_zero() {
            return Err(Solution::Infeasible);
        }

        // Every remaining basic artificial is zero. Any nonzero original
        // coefficient can pivot it out without changing the feasible point.
        for row in (0..self.m).rev() {
            if self.basis[row].is_some_and(|j| j >= self.n) {
                if let Some(col) = (0..self.n).find(|&j| !self.matrix.index(row, j).is_zero()) {
                    self.pivot(row, col);
                } else {
                    // This equation has reduced to 0 = 0.
                    self.matrix.remove_row(row);
                    self.basis.remove(row);
                    self.m -= 1;
                }
            }
        }
        self.strip_artificials();
        Ok(())
    }
}
