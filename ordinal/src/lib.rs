pub fn num_to_ordinal(x: u32) -> String {
    let st = x.to_string();
    let th = "4567890";
    let mut result = String::from("");
    let last_digit = x % 10;
    let last_two_digits = x % 100;
    if last_two_digits == 11 || last_two_digits == 12 || last_two_digits == 13 {
        return st+&"th".to_owned();
    }
    let last = st.chars().last().unwrap();
    if last_digit == 1 && last == '1' {
        result.push_str(&format!("{}st", st));
    } else if last_digit == 2 && last == '2' {
        result.push_str(&format!("{}nd", st));
    } else if last_digit == 3 && last == '3' {
        result.push_str(&format!("{}rd", st));
    } else if th.contains(last) {
        result.push_str(&format!("{}th", st));
    }
    result
}