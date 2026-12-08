use lalgebra_scalar::Scalar;
use matrix::Matrix;
use std::ops::{Add, Mul, Sub};

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Wrapper<const W: usize, const H: usize, T>(pub Matrix<W, H, T>);

impl<const W: usize, const H: usize, T> From<[[T; W]; H]> for Wrapper<W, H, T> {
    fn from(value: [[T; W]; H]) -> Self {
        Wrapper(Matrix(value))
    }
}

impl<const W: usize, const H: usize, T> Add for Wrapper<W, H, T>where T: Scalar<Item = T> + Add<Output = T>,{
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        let mut result = Matrix::zero();
        for row in 0..H {
            for col in 0..W {
                result.0[row][col] = self.0.0[row][col] + other.0.0[row][col];
            }
        }
        Wrapper(result)
    }
}

impl<const W: usize, const H: usize, T> Sub for Wrapper<W, H, T>where T: Scalar<Item = T> + Sub<Output = T>,{
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        let mut result = Matrix::zero();
        for row in 0..H {
            for col in 0..W {
                result.0[row][col] = self.0.0[row][col] - other.0.0[row][col];
            }
        }
        Wrapper(result)
    }
}

impl<const S: usize, T> Mul for Wrapper<S, S, T> where T: Scalar<Item = T> + Mul<Output = T> + Add<Output = T>,{
    type Output = Self;

    fn mul(self, other: Self) -> Self::Output {
        let mut result = Matrix::zero();
        for row in 0..S {
            for col in 0..S {
                let mut sum = T::zero();
                for k in 0..S {
                    sum = sum + (self.0.0[row][k] * other.0.0[k][col]);
                }
                result.0[row][col] = sum;
            }
        }
        Wrapper(result)
    }
}