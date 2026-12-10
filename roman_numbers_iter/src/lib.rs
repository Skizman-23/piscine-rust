impl RomanDigit {
    fn value(self) -> u32 {
        match self {
            Nulla => 0,
            I => 1,
            V => 5,
            X => 10,
            L => 50,
            C => 100,
            D => 500,
            M => 1000,
        }
    }
}

impl RomanNumber {
    fn to_u32(&self) -> u32 {
        let mut total = 0;
        let mut max = 0;
        for digit in self.0.iter().rev() {
            let v = digit.value();
            if v < max {
                total -= v;
            } else {
                total += v;
                max = v;
            }
        }
        total
    }
}

impl Iterator for RomanNumber {
    type Item = RomanNumber;

    fn next(&mut self) -> Option<Self::Item> {
        *self = RomanNumber::from(self.to_u32() + 1);
        Some(self.clone())
    }
}