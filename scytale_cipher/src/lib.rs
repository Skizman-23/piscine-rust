pub fn scytale_decoder(s: String, letters_per_turn: usize) -> Option<String> {
if s.is_empty()||letters_per_turn==0{
    return None
}
let mut result =String::from("");
let mut charf:Vec<char> =s.chars().collect();
for start in 0..letters_per_turn{
    for ch in (start..charf.len()).step_by(letters_per_turn){
        result.push(charf[ch]);
    }
}
return Some(result);
}