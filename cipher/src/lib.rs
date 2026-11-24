#[derive(Debug, PartialEq)]
pub struct CipherError {
pub    expected: String
}

pub fn cipher(original: &str, ciphered: &str) -> Result<(), CipherError> {
    let mut result=String::from("");
    let low="abcdefghijklmnopqrstuvwxyz";
    let upp="ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    for ch in original.chars(){
        if let Some(i)=low.find(ch){
            result.push(low.chars().nth(25-i).unwrap());
        }else if let Some(i)=upp.find(ch){
            result.push(upp.chars().nth(25-i).unwrap());
        }else{
            result.push(ch);
        }
    }
    if ciphered==result{
        Ok(())
    }else{
        Err(CipherError{expected:result})
    }
}
