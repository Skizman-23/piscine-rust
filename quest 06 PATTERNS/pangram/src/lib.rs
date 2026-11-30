pub fn is_pangram(s: &str) -> bool {
    let apha="abcdefghijklmnopqrstuvwxyz";
    let low=s.to_lowercase();
    for ch in apha.chars(){
        if !low.contains(ch){
            return false;
        }
    }
    return true;
}
