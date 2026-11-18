pub fn arrange_phrase(phrase: &str) ->String {
    let mut words:Vec<&str>= phrase.split(' ').collect();
    words.sort_by_key(|w| w.chars().find(|c| c.is_numeric()));
    let mut result=String::from("");
    for elment in words{
        let mut word=String::from("");
        for ch in elment.chars(){
            if ch.is_numeric(){
                continue;
            }
            word.push(ch);
        }
        result.push_str(&word);
        result.push(' ');
    }
    result.pop();
    result
}
