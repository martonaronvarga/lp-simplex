use crate::{rational::Rational, solution::Solution, tableau::Tableau};
use num_traits::{One, Zero};

impl Tableau {
    /// Maximize the objective starting from a complete, feasible basis.
    pub fn phase2(&mut self, c: &[Rational]) -> Solution {
        assert_eq!(c.len(), self.n);
        self.ensure_transform();
        let objective = self.matrix.row_mut(self.m);
        for (value, cost) in objective.iter_mut().zip(c) {
            *value = -cost;
        }
        objective[self.n] = Rational::zero();
        self.transform.row_mut(self.m).fill(Rational::zero());

        if let Err(enter) = self.optimize() {
            let mut direction = vec![Rational::zero(); self.n];
            direction[enter] = Rational::one();
            for (row, basic) in self.basis.iter().enumerate() {
                direction[basic.unwrap()] = -self.matrix.index(row, enter);
            }
            return Solution::Unbounded { direction };
        }

        let mut primal = vec![Rational::zero(); self.n];
        for (row, basic) in self.basis.iter().enumerate() {
            primal[basic.unwrap()] = self.rhs(row).clone();
        }
        Solution::Optimal {
            objective: self.objective_value(),
            primal,
            dual: self.transform.row(self.m).to_vec(),
        }
    }
}
