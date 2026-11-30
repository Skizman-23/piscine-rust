pub fn get_diamond(c: char) -> Vec<String> {
    let n = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".find(c).unwrap();
    let mut result = Vec::new();

    for i in 0..=n {
        result.push(row(i, n));
    }
    for i in (0..n).rev() {
        result.push(row(i, n));
    }
    result
}

fn row(i: usize, n: usize) -> String {
    let letter = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".chars().nth(i).unwrap();
    let mut s = String::new();
    for col in 0..=2 * n {
        if col == n - i || col == n + i {
            s.push(letter);
        } else {
            s.push(' ');
        }
    }
    s
}
