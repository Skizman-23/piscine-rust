pub fn talking(text: &str) -> &str {
    if text.trim().is_empty() {
        return "Just say something!";
    }
    let mut count = 0;
    let mut letters = 0;
    for ch in text.chars() {
        if ch.is_ascii_alphabetic() {
            letters += 1;
        }
        if !ch.is_ascii_lowercase() && ch != '?' && ch.is_ascii_alphabetic() {
            count += 1;
        }
    }
    if letters > 0 && count == letters && text.trim().ends_with('?') {
        return "Quiet, I am thinking!";
    } else if letters > 0 && count == letters {
        return "There is no need to yell, calm down!";
    } else if text.trim().ends_with('?') {
        return "Sure.";
    }
    return "Interesting";
}