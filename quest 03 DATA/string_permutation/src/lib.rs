pub fn is_permutation(s1: &str, s2: &str) -> bool {
    let mut a: Vec<char> = s1.chars().collect();
    let mut b: Vec<char> = s2.chars().collect();
    a.sort();
    b.sort();
    a == b
}