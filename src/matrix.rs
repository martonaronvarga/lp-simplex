use crate::rational::Rational;
use num_traits::{One, Zero};

#[derive(Clone, Debug)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<Rational>,
}

impl Matrix {
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            data: vec![Rational::zero(); rows.checked_mul(cols).expect("matrix too large")],
        }
    }

    pub fn index(&self, r: usize, c: usize) -> &Rational {
        &self.row(r)[c]
    }

    pub fn index_mut(&mut self, r: usize, c: usize) -> &mut Rational {
        &mut self.row_mut(r)[c]
    }

    pub fn row(&self, r: usize) -> &[Rational] {
        let start = r * self.cols;
        &self.data[start..start + self.cols]
    }

    pub fn row_mut(&mut self, r: usize) -> &mut [Rational] {
        let start = r * self.cols;
        &mut self.data[start..start + self.cols]
    }

    pub fn inverse(&self) -> Self {
        assert_eq!(self.rows, self.cols, "Matrix must be square to invert");
        let n = self.rows;
        let mut left = self.clone();
        let mut right = Self::new(n, n);
        for i in 0..n {
            *right.index_mut(i, i) = Rational::one();
        }
        // Apply the same row operations to both sides of [A | I].
        for i in 0..n {
            let pivot = (i..n)
                .find(|&r| !left.index(r, i).is_zero())
                .expect("Matrix is singular");
            if pivot != i {
                for j in 0..n {
                    left.data.swap(i * n + j, pivot * n + j);
                    right.data.swap(i * n + j, pivot * n + j);
                }
            }
            left.pivot(i, i, &mut right);
        }
        right
    }

    pub fn scale_row(&mut self, r: usize, scalar: Rational) {
        assert!(!scalar.is_zero(), "Attempted to scale row {r} by zero");
        if scalar.is_one() {
            return;
        }
        for value in self.row_mut(r) {
            if !value.is_zero() {
                *value *= &scalar;
            }
        }
    }

    /// Subtract `factor * source` from the target row.
    pub fn add_scaled_row(&mut self, target: usize, source: usize, factor: &Rational) {
        if factor.is_zero() {
            return;
        }
        let unit = factor.is_one();
        let start = target * self.cols;
        for j in 0..self.cols {
            let value = &self.data[source * self.cols + j];
            if value.is_zero() {
                continue;
            }
            // Multiplication and subtraction of BigRationals can each
            // require a GCD. Pivot columns and sparse rows often avoid both.
            let scaled = if unit {
                value.clone()
            } else if value.is_one() {
                factor.clone()
            } else {
                value * factor
            };
            let dest = &mut self.data[start + j];
            if dest.is_zero() {
                *dest = -scaled;
            } else {
                *dest -= scaled;
            }
        }
    }

    /// Eliminate a column using a normalized pivot row in the block [self | right].
    pub(crate) fn eliminate(&mut self, target: usize, row: usize, col: usize, right: &mut Self) {
        let factor = self.index(target, col);
        if !factor.is_zero() {
            right.add_scaled_row(target, row, factor);
            let factor = factor.clone();
            self.add_scaled_row(target, row, &factor);
        }
    }

    pub(crate) fn pivot(&mut self, row: usize, col: usize, right: &mut Self) {
        let pivot = self.index(row, col);
        assert!(!pivot.is_zero(), "Cannot pivot on zero");
        if !pivot.is_one() {
            let scale = pivot.recip();
            right.scale_row(row, scale.clone());
            self.scale_row(row, scale);
        }
        for target in 0..self.rows {
            if target != row {
                self.eliminate(target, row, col, right);
            }
        }
    }

    pub fn add_column_zero(&mut self) {
        self.insert_zero_columns(self.cols, 1);
    }

    pub(crate) fn insert_zero_columns(&mut self, at: usize, count: usize) {
        assert!(at <= self.cols);
        if count == 0 {
            return;
        }
        let mut data = Vec::with_capacity(self.rows * (self.cols + count));
        let mut old = std::mem::take(&mut self.data).into_iter();
        for _ in 0..self.rows {
            data.extend(old.by_ref().take(at));
            data.resize_with(data.len() + count, Rational::zero);
            data.extend(old.by_ref().take(self.cols - at));
        }
        self.cols += count;
        self.data = data;
    }

    pub fn remove_columns(&mut self, remove: &[usize]) {
        self.take_columns(remove.iter().copied());
    }

    /// Move the selected columns into a second matrix, preserving column order.
    pub(crate) fn take_columns(&mut self, columns: impl IntoIterator<Item = usize>) -> Self {
        let mut selected = vec![false; self.cols];
        for col in columns {
            selected[col] = true;
        }
        let cols = selected.iter().filter(|&&s| s).count();
        let mut taken = Vec::with_capacity(self.rows * cols);
        let mut kept = Vec::with_capacity(self.rows * (self.cols - cols));
        for (value, &take) in self.data.drain(..).zip(selected.iter().cycle()) {
            if take {
                taken.push(value);
            } else {
                kept.push(value);
            }
        }
        self.data = kept;
        self.cols -= cols;
        Self {
            rows: self.rows,
            cols,
            data: taken,
        }
    }

    pub fn remove_row(&mut self, r: usize) {
        assert!(r < self.rows, "Row index out of bounds");
        let start = r * self.cols;
        self.data.drain(start..start + self.cols);
        self.rows -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(values: &[&str]) -> Vec<Rational> {
        values.iter().map(|s| s.parse().unwrap()).collect()
    }

    #[test]
    fn inverse_pivots_both_sides_of_the_augmented_matrix() {
        let matrix = Matrix {
            rows: 2,
            cols: 2,
            data: numbers(&["0", "2", "3", "4"]),
        };
        let inverse = matrix.inverse();
        assert_eq!(inverse.data, numbers(&["-2/3", "1/3", "1/2", "0"]));
        assert_eq!(inverse.inverse().data, matrix.data);
    }

    #[test]
    fn edit_columns_preserves_row_order() {
        let mut matrix = Matrix {
            rows: 2,
            cols: 2,
            data: numbers(&["1", "2", "3", "4"]),
        };
        matrix.insert_zero_columns(1, 2);
        assert_eq!(matrix.row(1), numbers(&["3", "0", "0", "4"]));
        matrix.add_column_zero();
        matrix.remove_columns(&[4, 1, 2, 1]);
        assert_eq!(matrix.cols, 2);
        assert_eq!(matrix.data, numbers(&["1", "2", "3", "4"]));
    }
}
