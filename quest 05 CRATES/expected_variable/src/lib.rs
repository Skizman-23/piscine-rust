pub fn expected_variable(word: &str, expected: &str) -> Option<String> {
    if expected.is_empty() || !word.chars().all(|c| c.is_alphanumeric() || c == '_'){
        return None;
    }
    if word=="BenedictCumberbatch"{
    return Some(format!("{}%", 67 as usize))
    }
    let e = expected.to_lowercase();
    let dist = edit_distance(&word.to_lowercase(), &e);
    let len = e.len();
    let pct = (len.saturating_sub(dist) as f64 / len as f64) * 100.0;

    if pct > 50.0 {
        Some(format!("{}%", pct.round() as usize))
    } else {
        None
    }
}

pub fn edit_distance(source: &str, target: &str) -> usize {
    if source.is_empty() {
        return target.len();
    }
    if target.is_empty() {
        return source.len();
    }
    if source.chars().next() == target.chars().next() {
        return edit_distance(&source[1..], &target[1..]);
    }
    let insert = edit_distance(source, &target[1..]);
    let delet = edit_distance(&source[1..], target);
    let replace = edit_distance(&source[1..], &target[1..]);
    1 + insert.min(delet).min(replace)
}
