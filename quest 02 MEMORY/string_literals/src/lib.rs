pub fn is_empty(v: &str) -> bool {
    if v.len()==0{
        return true;
    }
    false
    //or v.is_empty()
}

pub fn is_ascii(v: &str) -> bool {
let result=v.as_bytes();
for elment in result{
    if *elment>127{
        return false
    }
}
true
//or v.is_ascii()
}

pub fn contains(v: &str, pat: &str) -> bool {
    v.contains(pat)
}

pub fn split_at(v: &str, index: usize) -> (&str, &str) {
v.split_at(index)
}

pub fn find(v: &str, pat: char) -> usize {
for (i,ch) in v.chars().enumerate(){
    if ch==pat{
    return i;
    }
}
0
}