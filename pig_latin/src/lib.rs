pub fn pig_latin(text: &str) -> String {
    let valoues = "aeuioAEUIO";
    let sentnce = text.to_string();
    let charf: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut result = String::from("");

    while i < charf.len() {
        if valoues.contains(charf[i]) {
            if i == 0 {
                result.push_str(&format!("{}ay", sentnce));
                return result;
            } else {
                let rest: String = charf[i..].iter().collect();
                let start: String = charf[..i].iter().collect();
                result.push_str(&format!("{}{}ay", rest, start));
                return result;
            }
        }
        i += 1;
    }

    sentnce
}