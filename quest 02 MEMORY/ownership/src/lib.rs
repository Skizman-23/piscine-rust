pub fn first_subword(mut s: String) -> String {
let mut result=String::from("");
for (i,ch) in s.chars().enumerate(){
    if i !=0 &&(ch=='_'||ch.is_uppercase()){
        break;
    }
    result.push(ch);
}
result
}