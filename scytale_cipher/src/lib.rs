pub fn scytale_cipher(message: &str, i: usize) -> String {
if message.is_empty()||i==0{
    return "".to_string();
}
let mut result =String::from("");
let mut charf:Vec<char> =message.chars().collect();
charf.resize((charf.len() + i - 1) / i * i, ' ');
for start in 0..i{
    for ch in (start..charf.len()).step_by(i){
        result.push(charf[ch]);
    }
}
return result.trim_end().to_string();
}