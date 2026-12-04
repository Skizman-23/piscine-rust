use crate::RomanDigit::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RomanDigit {
    Nulla,
    I,
    V,
    X,
    L,
    C,
    D,
    M,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RomanNumber(pub Vec<RomanDigit>);

impl From<u32> for RomanNumber {
    fn from(mut n: u32) -> Self {
        let mut v = Vec::new();

        if n == 0 {
            v.push(Nulla);
        }

        while n >= 1000 { v.push(M); n -= 1000; }
        if n >= 900 { v.push(C); v.push(M); n -= 900; }
        if n >= 500 { v.push(D); n -= 500; }
        if n >= 400 { v.push(C); v.push(D); n -= 400; }
        while n >= 100 { v.push(C); n -= 100; }
        if n >= 90 { v.push(X); v.push(C); n -= 90; }
        if n >= 50 { v.push(L); n -= 50; }
        if n >= 40 { v.push(X); v.push(L); n -= 40; }
        while n >= 10 { v.push(X); n -= 10; }
        if n >= 9 { v.push(I); v.push(X); n -= 9; }
        if n >= 5 { v.push(V); n -= 5; }
        if n >= 4 { v.push(I); v.push(V); n -= 4; }
        while n >= 1 { v.push(I); n -= 1; }

        RomanNumber(v)
    }
}