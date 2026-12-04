use std::ops::{Add, Div, Mul, Sub};

pub trait Scalar: Add + Sub + Mul + Div {
    type Item;
    fn zero() -> Self::Item;
    fn one() -> Self::Item;
}

impl Scalar for u32 {
    type Item = u32;
    fn zero() -> u32 {
        0
    }
    fn one() -> u32 {
        1
    }
}
impl Scalar for u64 {
    type Item = u64;
    fn zero() -> u64 {
        0
    }
    fn one() -> u64 {
        1
    }
}
impl Scalar for i32 {
    type Item = i32;
    fn zero() -> i32 {
        0
    }
    fn one() -> i32 {
        1
    }
}
impl Scalar for i64 {
    type Item = i64;
    fn zero() -> i64 {
        0
    }
    fn one() -> i64 {
        1
    }
}
impl Scalar for f32 {
    type Item = f32;
    fn zero() -> f32 {
        0.0
    }
    fn one() -> f32 {
        1.0
    }
}
impl Scalar for f64 {
    type Item = f64;
    fn zero() -> f64 {
        0.0
    }
    fn one() -> f64 {
        1.0
    }
}
