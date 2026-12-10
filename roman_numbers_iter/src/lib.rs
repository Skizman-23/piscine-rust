impl Iterator for RomanNumber {
    type Item = RomanNumber;

    fn next(&mut self) -> Option<Self::Item> {
        let (mut n, mut max) = (0, 0);
        for &d in self.0.iter().rev() {
            let v = [0, 1, 5, 10, 50, 100, 500, 1000][d as usize];
            if v < max {
                n -= v;
            } else {
                n += v;
                max = v;
            }
        }
        *self = RomanNumber::from(n + 1);
        Some(self.clone())
    }
}