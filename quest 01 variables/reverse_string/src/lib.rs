pub fn rev_str(input: &str) -> String {
let mut result=String::from("");
for ch in input.chars().rev(){
    result.push(ch);
}
result
}
