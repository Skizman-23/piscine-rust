pub fn rotate(input: &str, key: i8) -> String {
    let low = "abcdefghijklmnopqrstuvwxyz";
    let upp = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut result = String::from("");
    for ch in input.chars() {
        if let Some(i) = low.find(ch) {
            result.push(low.chars().nth(((i as i32 + key as i32).rem_euclid(26)) as usize).unwrap());
        } else if let Some(i) = upp.find(ch) {
            result.push(upp.chars().nth(((i as i32 + key as i32).rem_euclid(26)) as usize).unwrap());
        } else {
            result.push(ch);
        }
    }
    result
}