pub fn is_permutation(s1: &str, s2: &str) -> bool {
    if s1.len()!=s2.len(){
        return false;
    }
    if s1.is_empty()&&s2.is_empty(){
        return true;
    }
    let mut count=0;
    for ch in s1.chars(){
        for st in s2.chars(){
            if ch==st{
                count+=1;
                break;
            }
        }
    }
    if count==s1.len(){
        return true;
    }
    false
}