use lalgebra_scalar::Scalar;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl<T: Clone> Matrix<T> {
    pub fn number_of_cols(&self) -> usize {
        self.0.first().map_or(0, |row| row.len())
    }

    pub fn number_of_rows(&self) -> usize {
        self.0.len()
    }

    pub fn row(&self, n: usize) -> Vec<T> {
        self.0[n].clone()
    }

    pub fn col(&self, n: usize) -> Vec<T> {
        self.0.iter().map(|row| row[n].clone()).collect()
    }
}


impl<T> Mul for Matrix<T>
where
    T: Scalar<Item = T> + Clone + Add<Output = T> + Mul<Output = T>,
{
    type Output = Option<Matrix<T>>;

    fn mul(self, rhs: Self) -> Self::Output {
        if self.number_of_cols() != rhs.number_of_rows() {
            return None;
        }

        let mut res = vec![vec![T::zero(); rhs.number_of_cols()]; self.number_of_rows()];

        for r in 0..self.number_of_rows() {
            for c in 0..rhs.number_of_cols() {
                for k in 0..self.number_of_cols() {
                    res[r][c] = res[r][c].clone() + self.0[r][k].clone() * rhs.0[k][c].clone();
                }
            }
        }

        Some(Matrix(res))
    }
}