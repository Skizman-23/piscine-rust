pub fn pig_latin(text: &str) -> String {
    let vowels = "aeiouAEIOU";
    let chars: Vec<char> = text.chars().collect();
    for i in 0..chars.len() {
        if vowels.contains(chars[i]) {
            if i > 1 && (chars[i] == 'u' || chars[i] == 'U') && (chars[i - 1] == 'q' || chars[i - 1] == 'Q') {
                continue;
            }

            let rest: String = chars[i..].iter().collect();
            let start: String = chars[..i].iter().collect();
            return format!("{}{}ay", rest, start);
        }
    }
    text.to_string()
}