use std::ops::{Add, Div, Mul, Sub};

pub trait Scalar:
    Copy
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Sized
{
    type Item;

    fn zero() -> Self::Item;
    fn one() -> Self::Item;
}

impl<T> Scalar for T
where
    T: Copy + Add<Output = T> + Sub<Output = T> + Mul<Output = T> + Div<Output = T> + From<u8>,
{
    type Item = T;

    fn zero() -> Self::Item {
        0u8.into()
    }

    fn one() -> Self::Item {
        1u8.into()
    }
}