pub fn initials(names: Vec<&str>) -> Vec<String> {
    let mut result=vec![];
    for elment in names{
        let mut s=String::from("");
        let mut prev=' ';
        for ch in elment.chars(){
            if prev==' '{
            if !s.is_empty(){
                s.push(' ');
            }
            s.push(ch);
            s.push('.');
            }
            prev=ch;
        }
        result.push(s);
    }
    result
}
pub fn main(){

}