use std::ops::Add;

pub fn add_curry<T: Add<Output = T> + Copy>(x: T) -> impl Fn(T) -> T {
    move |y| x + y
}

pub fn twice<T, F>(f: F) -> impl Fn(T) -> T
where
    F: Fn(T) -> T,
{
    move |x| f(f(x))
}