use lalgebra_scalar::Scalar;
use std::ops::Add;

#[derive(Debug, PartialEq)]
pub struct Vector<T: Scalar>(pub Vec<T>);

impl<T: Scalar> Add for Vector<T> {
    type Output = Option<Vector<T>>;
    fn add(self, rhs: Self) -> Self::Output {
        if self.0.len() != rhs.0.len() {
            return None;
        }

        let result: Vec<T> = self.0.into_iter().zip(rhs.0).map(|(a, b)| a + b).collect();
        Some(Vector(result))
    }
}

impl<T: Scalar<Item = T> + Copy> Vector<T> {
    pub fn dot(self, rhs: Self) -> Option<T> {
        if self.0.len() != rhs.0.len() {
            return None;
        }

        let mut result = T::zero();

        for i in 0..self.0.len() {
            result = result + self.0[i].clone() * rhs.0[i].clone();
        }

        Some(result)
    }
}